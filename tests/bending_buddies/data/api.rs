use bending_buddies::data::api::{BendingBuddyApi, BendingBuddyApiImpl};
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::test_constant::{
    GET_ALL_BENDING_BUDDIES_PATH, GET_BENDING_BUDDY_BY_NAME_PATH_WITH_KORRA_INPUT, KORRA_PARAMETER,
    SAMPLE_RESPONSE_FOR_GET_ALL_BENDING_BUDDIES,
    SAMPLE_RESPONSE_FOR_GET_BENDING_BUDDY_BY_NAME_WITH_KORRA_INPUT,
};

async fn set_up_mock_web_server() -> (MockServer, BendingBuddyApiImpl) {
    let mock_web_server = MockServer::start().await;
    let bending_buddy_api_for_test = BendingBuddyApiImpl::new(
        reqwest::Client::new(),
        format!("{}/", mock_web_server.uri()),
    );
    (mock_web_server, bending_buddy_api_for_test)
}

/// Answers the next request, and only that one, with `body`.
async fn enqueue_response(mock_web_server: &MockServer, body: &str) {
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .up_to_n_times(1)
        .mount(mock_web_server)
        .await;
}

/// The path and query of the only request the server received.
async fn take_request_path(mock_web_server: &MockServer) -> String {
    let requests = mock_web_server
        .received_requests()
        .await
        .expect("request recording is on by default");
    assert_eq!(requests.len(), 1);
    let url = &requests[0].url;
    match url.query() {
        Some(query) => format!("{}?{query}", url.path()),
        None => url.path().to_string(),
    }
}

/// Response validation test
#[tokio::test]
async fn when_get_all_bending_buddies_request_returns_valid_response_element() {
    let (mock_web_server, bending_buddy_api_for_test) = set_up_mock_web_server().await;
    enqueue_response(
        &mock_web_server,
        SAMPLE_RESPONSE_FOR_GET_ALL_BENDING_BUDDIES,
    )
    .await;

    let response = bending_buddy_api_for_test
        .get_all_bending_buddies()
        .await
        .expect("the sample response parses");

    assert!(response.as_ref().and_then(|list| list.first()).is_some());
}

/// Path validation test of get_all_bending_buddies request
#[tokio::test]
async fn when_get_all_bending_buddies_request_path_is_same() {
    let (mock_web_server, bending_buddy_api_for_test) = set_up_mock_web_server().await;
    enqueue_response(
        &mock_web_server,
        SAMPLE_RESPONSE_FOR_GET_ALL_BENDING_BUDDIES,
    )
    .await;

    let response = bending_buddy_api_for_test
        .get_all_bending_buddies()
        .await
        .expect("the sample response parses");
    let request_path = take_request_path(&mock_web_server).await;

    assert!(response.is_some());
    assert_eq!(request_path, GET_ALL_BENDING_BUDDIES_PATH);
}

/// Null check test of get_all_bending_buddies request response
#[tokio::test]
async fn when_get_all_bending_buddies_request_response_is_not_null() {
    let (mock_web_server, bending_buddy_api_for_test) = set_up_mock_web_server().await;
    enqueue_response(
        &mock_web_server,
        SAMPLE_RESPONSE_FOR_GET_ALL_BENDING_BUDDIES,
    )
    .await;

    let response = bending_buddy_api_for_test
        .get_all_bending_buddies()
        .await
        .expect("the sample response parses");

    assert!(response.is_some());
}

/// Path validation test of get_bending_buddy_by_name request with Korra input
#[tokio::test]
async fn when_get_bending_buddy_by_name_request_with_korra_input_path_is_same() {
    let (mock_web_server, bending_buddy_api_for_test) = set_up_mock_web_server().await;
    enqueue_response(
        &mock_web_server,
        SAMPLE_RESPONSE_FOR_GET_BENDING_BUDDY_BY_NAME_WITH_KORRA_INPUT,
    )
    .await;

    let response = bending_buddy_api_for_test
        .get_bending_buddy_by_name(KORRA_PARAMETER)
        .await
        .expect("the sample response parses");
    let request_path = take_request_path(&mock_web_server).await;

    assert!(response.is_some());
    assert_eq!(
        request_path,
        GET_BENDING_BUDDY_BY_NAME_PATH_WITH_KORRA_INPUT
    );
}

/// Null check test of get_bending_buddy_by_name request response with Korra input
#[tokio::test]
async fn when_get_bending_buddy_by_name_request_is_not_null() {
    let (mock_web_server, bending_buddy_api_for_test) = set_up_mock_web_server().await;
    enqueue_response(
        &mock_web_server,
        SAMPLE_RESPONSE_FOR_GET_BENDING_BUDDY_BY_NAME_WITH_KORRA_INPUT,
    )
    .await;

    let response = bending_buddy_api_for_test
        .get_bending_buddy_by_name(KORRA_PARAMETER)
        .await
        .expect("the sample response parses");

    assert!(response.is_some());
}

/// Response correctness test of get_bending_buddy_by_name request with Korra input
#[tokio::test]
async fn when_get_bending_buddy_by_name_request_with_korra_parameter_is_return_correct_response() {
    let (mock_web_server, bending_buddy_api_for_test) = set_up_mock_web_server().await;
    enqueue_response(
        &mock_web_server,
        SAMPLE_RESPONSE_FOR_GET_BENDING_BUDDY_BY_NAME_WITH_KORRA_INPUT,
    )
    .await;

    let response = bending_buddy_api_for_test
        .get_bending_buddy_by_name(KORRA_PARAMETER)
        .await
        .expect("the sample response parses");

    assert_eq!(
        response
            .as_ref()
            .and_then(|list| list.first())
            .and_then(|item| item.name.as_deref()),
        Some(KORRA_PARAMETER)
    );
}
