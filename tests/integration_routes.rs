// Rust guideline compliant 2026-11-30
//! Integration tests for HTTP routes and session management.
//!
//! Covers full request/response cycles with `axum-test`. The server keeps
//! cookies between requests, so each test behaves like one browser session.

mod common;

use std::collections::HashSet;

use axum::{
    Router,
    routing::{get, post},
};
use axum_test::{TestResponse, TestServer, TestServerConfig};
use rust_flashcards::{
    config::Config,
    content::{images, markdown},
    db::queries,
    routes::{self, AppState},
};
use tower_http::services::ServeDir;
use tower_sessions::{MemoryStore, SessionManagerLayer};

/// Cards loaded by the test server.
const CARDS: &str = "\
Question : Math - Algebra - What is 2+2?
Answer : 4

Question : Math - Geometry - What is a triangle?
Answer : A polygon with three sides

Question : Science - Physics - What is gravity?
Answer : A fundamental force

Question : Cargo & Données - Tools - Which library?
Answer : scikit-learn";

/// Question of every card in [`CARDS`].
const QUESTIONS: [&str; 4] = [
    "What is 2+2?",
    "What is a triangle?",
    "What is gravity?",
    "Which library?",
];

/// File name of the image-only card.
const IMAGE: &str = "diagram.png";

/// Form fields that select every card.
const ALL_CARDS: &[(&str, &str)] = &[
    ("all_categories", "on"),
    ("all_subcategories", "on"),
    ("all_images", "on"),
];

/// Creates a test server that loads [`CARDS`] and keeps the session cookie.
fn setup_test_server() -> TestServer {
    let (pool, _temp_dir) = common::create_test_pool().unwrap();
    load_cards(&pool, CARDS);
    start_server(pool)
}

/// Creates a test server that loads the given cards and the image-only card [`IMAGE`].
fn setup_server_with_image(cards: &str) -> TestServer {
    let (pool, _temp_dir) = common::create_test_pool().unwrap();
    load_cards(&pool, cards);

    let deck_dir = tempfile::TempDir::new().unwrap();
    let img_dir = deck_dir.path().join("img");
    std::fs::create_dir(&img_dir).unwrap();
    std::fs::write(img_dir.join(IMAGE), "").unwrap();
    images::load_images(&pool, img_dir.to_str().unwrap()).unwrap();

    start_server(pool)
}

fn load_cards(pool: &common::DbPool, cards: &str) {
    let md_dir = tempfile::TempDir::new().unwrap();
    std::fs::write(md_dir.path().join("test.md"), cards).unwrap();
    markdown::load_markdown(pool, md_dir.path().to_str().unwrap()).unwrap();
}

/// Starts a server for the cards already in the database.
fn start_server(pool: common::DbPool) -> TestServer {
    queries::populate_fts_table(&pool).unwrap();

    let config = Config {
        database_url: "./test.db".to_string(),
        port: 8080,
        deck_id: "test".to_string(),
        deck_display_name: "Test Deck".to_string(),
        md_path: "./static/test/md".to_string(),
        img_path: "./static/test/img".to_string(),
    };

    // Same routes as in `main.rs`
    let app = Router::new()
        .route("/", get(routes::landing))
        .route("/apply_filters", post(routes::apply_filters))
        .route("/practice", get(routes::practice))
        .route("/reset_session", get(routes::reset_session))
        .nest_service("/static", ServeDir::new("./static"))
        .layer(SessionManagerLayer::new(MemoryStore::default()))
        .with_state(AppState { pool, config });

    TestServerConfig::builder()
        .save_cookies()
        .build_server(app)
        .unwrap()
}

/// Submits the filter form and checks where it redirects.
async fn apply_filters(server: &TestServer, fields: &[(&str, &str)], expected_location: &str) {
    let response = server.post("/apply_filters").form(fields).await;
    assert_redirect(&response, expected_location);
}

#[track_caller]
fn assert_redirect(response: &TestResponse, expected_location: &str) {
    response.assert_status_see_other();
    assert_eq!(response.header("location"), expected_location);
}

/// Loads a page and returns its HTML.
async fn load_page(server: &TestServer, path: &str) -> String {
    let response = server.get(path).await;
    response.assert_status_ok();
    response.text()
}

#[track_caller]
fn assert_contains(html: &str, expected: &str) {
    assert!(html.contains(expected), "`{expected}` not found in: {html}");
}

/// Returns the question of the card displayed on a practice page.
#[track_caller]
fn displayed_question(html: &str) -> &'static str {
    let found: Vec<_> = QUESTIONS
        .into_iter()
        .filter(|question| html.contains(question))
        .collect();
    assert_eq!(
        found.len(),
        1,
        "expected one known question, found {found:?} in: {html}"
    );
    found[0]
}

/// Returns whether the checkbox that has the given attribute is checked.
#[track_caller]
fn is_checked(html: &str, attribute: &str) -> bool {
    let (_, rest) = html
        .split_once(attribute)
        .unwrap_or_else(|| panic!("no checkbox with `{attribute}` in: {html}"));
    let (attributes, _) = rest.split_once('>').expect("the input tag must be closed");
    attributes.split_whitespace().any(|word| word == "checked")
}

/// Tests that the landing page shows the deck and the default filters.
#[tokio::test]
async fn test_landing_page_renders() {
    let server = setup_test_server();

    let html = load_page(&server, "/").await;

    assert_contains(&html, "Test Deck");
    assert_contains(&html, "4 total cards");
    assert!(is_checked(&html, r#"name="all_categories""#));
    assert!(is_checked(&html, r#"name="all_subcategories""#));
    assert!(is_checked(&html, r#"name="all_images""#));
}

/// Tests that the practice page shows a card and the number of cards.
#[tokio::test]
async fn test_practice_displays_flashcard() {
    let server = setup_test_server();
    apply_filters(&server, ALL_CARDS, "/practice").await;

    let html = load_page(&server, "/practice").await;

    displayed_question(&html);
    assert_contains(&html, "<small>4 cards</small>");
}

/// Tests that no card repeats until all the cards have been shown.
#[tokio::test]
async fn test_practice_avoids_seen_cards() {
    // Cards are random. Without seen-card tracking, one round passes by chance
    // in 9% of the runs, and three rounds in less than 0.1%.
    const ROUNDS: usize = 3;

    let server = setup_test_server();
    apply_filters(&server, ALL_CARDS, "/practice").await;

    for round in 1..=ROUNDS {
        let mut seen = HashSet::new();
        for _ in 0..QUESTIONS.len() {
            let question = displayed_question(&load_page(&server, "/practice").await);
            assert!(
                seen.insert(question),
                "`{question}` repeated in round {round}, after {seen:?}"
            );
        }
    }
}

/// Tests that selecting a category without any subcategory shows an error once.
#[tokio::test]
async fn test_filter_validation_error() {
    const ERROR: &str = "Please select at least one subcategory for the selected categories";

    let server = setup_test_server();
    apply_filters(
        &server,
        &[("categories", "Math"), ("all_images", "on")],
        "/",
    )
    .await;

    assert_contains(&load_page(&server, "/").await, ERROR);

    let reloaded = load_page(&server, "/").await;
    assert!(
        !reloaded.contains(ERROR),
        "the error must be shown only once: {reloaded}"
    );
}

/// Tests that the landing page restores the filters applied earlier.
#[tokio::test]
async fn test_session_persistence() {
    let server = setup_test_server();
    apply_filters(
        &server,
        &[
            ("keywords", "math"),
            ("categories", "Math"),
            ("subcategories", "Algebra"),
            ("all_images", "on"),
        ],
        "/practice",
    )
    .await;

    let html = load_page(&server, "/").await;

    assert_contains(&html, "1 matching cards");
    assert_contains(&html, r#"value="math""#);
    assert!(!is_checked(&html, r#"name="all_categories""#));
    assert!(is_checked(&html, r#"value="Math""#));
    assert!(!is_checked(&html, r#"value="Science""#));
    assert!(!is_checked(&html, r#"name="all_subcategories""#));
    assert!(is_checked(&html, r#"value="Algebra""#));
    assert!(!is_checked(&html, r#"value="Geometry""#));
    assert!(is_checked(&html, r#"name="all_images""#));
}

/// Tests that resetting the session clears the active filters.
#[tokio::test]
async fn test_reset_session() {
    let server = setup_test_server();
    apply_filters(
        &server,
        &[
            ("keywords", "gravity"),
            ("categories", "Science"),
            ("subcategories", "Physics"),
            ("all_images", "on"),
        ],
        "/practice",
    )
    .await;

    let before = load_page(&server, "/").await;
    assert_contains(&before, "1 matching cards");
    assert_contains(&before, r#"value="gravity""#);
    assert!(is_checked(&before, r#"value="Science""#));

    assert_contains(
        &load_page(&server, "/reset_session").await,
        "Your session has been cleared.",
    );

    let after = load_page(&server, "/").await;
    assert_contains(&after, "4 total cards");
    assert!(
        !after.contains("gravity"),
        "the keyword must be cleared: {after}"
    );
    assert!(is_checked(&after, r#"name="all_categories""#));
    assert!(is_checked(&after, r#"name="all_subcategories""#));
    assert!(!is_checked(&after, r#"value="Science""#));
}

/// Tests that a category selects all its cards, and no others.
#[tokio::test]
async fn test_filtered_card_count() {
    let server = setup_test_server();
    apply_filters(
        &server,
        &[
            ("categories", "Math"),
            ("all_subcategories", "on"),
            ("all_images", "on"),
        ],
        "/practice",
    )
    .await;

    assert_contains(&load_page(&server, "/").await, "2 matching cards");

    let mut shown = HashSet::new();
    for _ in 0..2 {
        let html = load_page(&server, "/practice").await;
        assert_contains(&html, "<small>2 cards</small>");
        shown.insert(displayed_question(&html));
    }
    assert_eq!(
        shown,
        HashSet::from(["What is 2+2?", "What is a triangle?"])
    );
}

/// Tests that a keyword selects only the matching card.
#[tokio::test]
async fn test_keyword_filtering() {
    let server = setup_test_server();
    let mut fields = ALL_CARDS.to_vec();
    fields.push(("keywords", "triangle"));
    apply_filters(&server, &fields, "/practice").await;

    assert_contains(&load_page(&server, "/").await, "1 matching cards");

    let html = load_page(&server, "/practice").await;
    assert_contains(&html, "<small>1 cards</small>");
    assert_eq!(displayed_question(&html), "What is a triangle?");
}

/// Tests that special characters in filters reach the database intact.
#[tokio::test]
async fn test_filters_with_special_characters() {
    let server = setup_test_server();

    // Form values are percent-encoded on the wire, as in a browser.
    apply_filters(
        &server,
        &[
            ("keywords", "scikit-learn"),
            ("categories", "Cargo & Données"),
            ("all_subcategories", "on"),
            ("all_images", "on"),
        ],
        "/practice",
    )
    .await;

    assert_contains(&load_page(&server, "/").await, "1 matching cards");
    assert_eq!(
        displayed_question(&load_page(&server, "/practice").await),
        "Which library?"
    );
}

/// Tests that filters without any matching card lead back to an error message.
///
/// Selecting no category means "images only", and the test deck has no images.
#[tokio::test]
async fn test_no_matching_cards() {
    let server = setup_test_server();
    apply_filters(
        &server,
        &[("all_subcategories", "on"), ("all_images", "on")],
        "/practice",
    )
    .await;

    assert_redirect(&server.get("/practice").await, "/");

    let html = load_page(&server, "/").await;
    assert_contains(&html, "0 matching cards");
    assert_contains(
        &html,
        "No cards match your filters. Please adjust your selection.",
    );
}

/// Tests that clearing "All images" hides image-only cards.
#[tokio::test]
async fn test_images_excluded() {
    let server = setup_server_with_image(CARDS);
    assert_contains(&load_page(&server, "/").await, "5 total cards");
    apply_filters(
        &server,
        &[("all_categories", "on"), ("all_subcategories", "on")],
        "/practice",
    )
    .await;

    assert_contains(&load_page(&server, "/").await, "4 matching cards");

    // One full round shows every matching card.
    for _ in 0..QUESTIONS.len() {
        let html = load_page(&server, "/practice").await;
        displayed_question(&html);
        assert!(!html.contains(IMAGE), "image card displayed: {html}");
    }
}

/// Tests that selecting no category shows only image-only cards.
///
/// A Markdown card without a category must not be mistaken for an image.
#[tokio::test]
async fn test_images_only_mode() {
    let server = setup_server_with_image(&format!(
        "{CARDS}\n\nQuestion : Who wrote Hamlet?\nAnswer : Shakespeare"
    ));
    assert_contains(&load_page(&server, "/").await, "6 total cards");
    apply_filters(
        &server,
        &[("all_subcategories", "on"), ("all_images", "on")],
        "/practice",
    )
    .await;

    assert_contains(&load_page(&server, "/").await, "1 matching cards");
    assert_contains(&load_page(&server, "/practice").await, IMAGE);
}
