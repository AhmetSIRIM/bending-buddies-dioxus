use core_presentation::utility::search_extensions::SearchExtensions;

const MINIMUM_SEARCH_LENGTH: usize = 2;

/// What the Home screen asks for.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum SearchQuery {
    AllCharacters,
    ByName(String),
}

impl SearchQuery {
    /// Reads the text of the search field, ignoring the whitespace around it. Returns
    /// `None` for a name too short to search for.
    fn from_input_text(input_text: &str) -> Option<Self> {
        let name = input_text.trim();
        if name.is_empty() {
            Some(Self::AllCharacters)
        } else if name.is_length_greater_or_equal_to(MINIMUM_SEARCH_LENGTH) {
            Some(Self::ByName(name.to_string()))
        } else {
            None
        }
    }
}

/// The latest query a request was started for.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RequestedQuery {
    pub(crate) query: SearchQuery,
    pub(crate) has_failed: bool,
}

/// The query to request for `input_text`: one that differs from the latest requested
/// query, or repeats it after a failure. Returns `None` when no request is needed.
pub(crate) fn next_query_to_request(
    input_text: &str,
    latest: Option<&RequestedQuery>,
) -> Option<SearchQuery> {
    SearchQuery::from_input_text(input_text).filter(|query| match latest {
        Some(latest) => latest.has_failed || latest.query != *query,
        None => true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn by_name(name: &str) -> SearchQuery {
        SearchQuery::ByName(name.to_string())
    }

    /// A latest query that is loading or has succeeded.
    fn requested(query: SearchQuery) -> RequestedQuery {
        RequestedQuery {
            query,
            has_failed: false,
        }
    }

    fn failed(query: SearchQuery) -> RequestedQuery {
        RequestedQuery {
            query,
            has_failed: true,
        }
    }

    #[test]
    fn when_nothing_was_requested_blank_text_asks_for_all_characters() {
        for blank_text in ["", "  "] {
            assert_eq!(
                next_query_to_request(blank_text, None),
                Some(SearchQuery::AllCharacters)
            );
        }
    }

    #[test]
    fn when_the_name_changes_it_is_requested() {
        let latest = requested(by_name("Ir"));

        for name in ["Iroh", "Iroh (United", "Ko"] {
            assert_eq!(
                next_query_to_request(name, Some(&latest)),
                Some(by_name(name))
            );
        }
    }

    #[test]
    fn when_the_field_is_cleared_after_a_search_all_characters_are_requested() {
        let latest = requested(by_name("Iroh"));

        assert_eq!(
            next_query_to_request("", Some(&latest)),
            Some(SearchQuery::AllCharacters)
        );
    }

    #[test]
    fn when_a_name_has_whitespace_around_it_the_trimmed_name_is_requested() {
        let latest = requested(SearchQuery::AllCharacters);

        assert_eq!(
            next_query_to_request("  Iroh ", Some(&latest)),
            Some(by_name("Iroh"))
        );
    }

    #[test]
    fn when_the_trimmed_name_is_one_character_nothing_is_requested() {
        for latest in [
            None,
            Some(requested(by_name("Ir"))),
            Some(failed(by_name("Ir"))),
        ] {
            assert_eq!(next_query_to_request(" I ", latest.as_ref()), None);
        }
    }

    #[test]
    fn when_the_query_repeats_the_latest_one_it_is_requested_only_after_a_failure() {
        for (input_text, query) in [
            ("", SearchQuery::AllCharacters),
            ("Iroh", by_name("Iroh")),
            ("Iroh ", by_name("Iroh")),
        ] {
            assert_eq!(
                next_query_to_request(input_text, Some(&requested(query.clone()))),
                None
            );
            assert_eq!(
                next_query_to_request(input_text, Some(&failed(query.clone()))),
                Some(query)
            );
        }
    }

    #[test]
    fn when_the_first_load_has_failed_a_name_is_requested() {
        let latest = failed(SearchQuery::AllCharacters);

        assert_eq!(
            next_query_to_request("Iroh", Some(&latest)),
            Some(by_name("Iroh"))
        );
    }
}
