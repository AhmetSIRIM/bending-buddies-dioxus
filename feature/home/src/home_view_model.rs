use std::future::Future;
use std::rc::Rc;

use core_common::mapper::BendingBuddyMapper;
use core_common::NetworkResponseState;
use core_domain::entity::BendingBuddyEntity;
use core_domain::usecase::{GetAllBendingBuddiesUseCase, GetBendingBuddyByNameUseCase};
use core_presentation::model::home::HomeUiState;
use core_presentation::strings::UNKNOWN_ERROR;
use dioxus::core::{spawn_forever, Task};
use dioxus::prelude::*;

use crate::search_query::{next_query_to_request, RequestedQuery, SearchQuery};
use crate::BendingBuddyHomeUiMapperImpl;

/// Home screen state that outlives the Home route, which unmounts on navigation.
///
/// Requests run on the root scope, so leaving the route does not cancel them. A new
/// request does: at most one is in flight, so a late answer never replaces a newer one.
#[derive(Clone, Copy, PartialEq)]
pub struct HomeViewModel {
    get_all_bending_buddies_use_case: CopyValue<Rc<dyn GetAllBendingBuddiesUseCase>>,
    get_bending_buddy_by_name_use_case: CopyValue<Rc<dyn GetBendingBuddyByNameUseCase>>,
    bending_buddy_list_mapper: BendingBuddyHomeUiMapperImpl,
    bending_buddy_home_ui_state: Signal<Option<HomeUiState>>,
    is_failure_unannounced: CopyValue<bool>,
    latest_query: CopyValue<Option<RequestedQuery>>,
    request_in_flight: CopyValue<Option<Task>>,
}

impl HomeViewModel {
    pub fn new(
        get_all_bending_buddies_use_case: Rc<dyn GetAllBendingBuddiesUseCase>,
        get_bending_buddy_by_name_use_case: Rc<dyn GetBendingBuddyByNameUseCase>,
        bending_buddy_list_mapper: BendingBuddyHomeUiMapperImpl,
    ) -> Self {
        Self {
            get_all_bending_buddies_use_case: CopyValue::new(get_all_bending_buddies_use_case),
            get_bending_buddy_by_name_use_case: CopyValue::new(get_bending_buddy_by_name_use_case),
            bending_buddy_list_mapper,
            bending_buddy_home_ui_state: Signal::new(None),
            is_failure_unannounced: CopyValue::new(false),
            latest_query: CopyValue::new(None),
            request_in_flight: CopyValue::new(None),
        }
    }

    pub fn bending_buddy_home_ui_state(&self) -> ReadSignal<Option<HomeUiState>> {
        self.bending_buddy_home_ui_state.into()
    }

    /// Whether the latest failure still has to be shown to the user. Returns `true` once
    /// per failure: the Error state stays, and the route reads it on every mount.
    pub fn take_failure_announcement(&self) -> bool {
        let mut is_failure_unannounced = self.is_failure_unannounced;
        is_failure_unannounced.replace(false)
    }

    /// Requests what `input_text` asks for, unless the latest request already covers it.
    /// Returns whether a request started.
    pub fn search(&self, input_text: &str) -> bool {
        let mut latest_query = self.latest_query;
        let Some(query) = next_query_to_request(input_text, latest_query.peek().as_ref()) else {
            return false;
        };
        latest_query.set(Some(RequestedQuery {
            query: query.clone(),
            has_failed: false,
        }));
        match query {
            SearchQuery::AllCharacters => self.get_all_bending_buddies(),
            SearchQuery::ByName(bending_buddy_name) => {
                self.get_bending_buddy_by_name(bending_buddy_name)
            }
        }
        true
    }

    fn get_all_bending_buddies(&self) {
        let home_view_model = *self;
        let get_all_bending_buddies_use_case = self.get_all_bending_buddies_use_case.cloned();
        self.replace_request_in_flight(async move {
            get_all_bending_buddies_use_case
                .invoke(&mut |response| home_view_model.on_response(response))
                .await;
        });
    }

    fn get_bending_buddy_by_name(&self, bending_buddy_name: String) {
        let home_view_model = *self;
        let get_bending_buddy_by_name_use_case = self.get_bending_buddy_by_name_use_case.cloned();
        self.replace_request_in_flight(async move {
            get_bending_buddy_by_name_use_case
                .invoke(&bending_buddy_name, &mut |response| {
                    home_view_model.on_response(response)
                })
                .await;
        });
    }

    fn on_response(&self, response: NetworkResponseState<Vec<BendingBuddyEntity>>) {
        let mut bending_buddy_home_ui_state = self.bending_buddy_home_ui_state;
        bending_buddy_home_ui_state.set(Some(match response {
            NetworkResponseState::Error(_) => {
                let mut latest_query = self.latest_query;
                if let Some(latest_query) = latest_query.write().as_mut() {
                    latest_query.has_failed = true;
                }
                let mut is_failure_unannounced = self.is_failure_unannounced;
                is_failure_unannounced.set(true);
                HomeUiState::Error {
                    message: UNKNOWN_ERROR,
                }
            }
            NetworkResponseState::Loading => HomeUiState::Loading,
            NetworkResponseState::Success(result) => HomeUiState::Success {
                home_ui_data_list: self.bending_buddy_list_mapper.map(Some(result)),
            },
        }))
    }

    fn replace_request_in_flight(&self, request: impl Future<Output = ()> + 'static) {
        let mut request_in_flight = self.request_in_flight;
        if let Some(task) = request_in_flight.take() {
            task.cancel();
        }
        request_in_flight.set(Some(spawn_forever(request)));
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::io;
    use std::pin::Pin;
    use std::sync::Arc;
    use std::time::Duration;

    use core_presentation::model::home::HomeUiData;
    use tokio::sync::oneshot;

    use super::*;

    fn bending_buddy(name: &str) -> BendingBuddyEntity {
        BendingBuddyEntity {
            name: name.to_string(),
            image_url: String::new(),
            affiliation: String::new(),
        }
    }

    /// Answers with one character named "all" at once.
    struct StubGetAllBendingBuddiesUseCase;

    impl GetAllBendingBuddiesUseCase for StubGetAllBendingBuddiesUseCase {
        fn invoke<'a>(
            &'a self,
            emit: &'a mut dyn FnMut(NetworkResponseState<Vec<BendingBuddyEntity>>),
        ) -> Pin<Box<dyn Future<Output = ()> + 'a>> {
            Box::pin(async move {
                emit(NetworkResponseState::Loading);
                emit(NetworkResponseState::Success(vec![bending_buddy("all")]));
            })
        }
    }

    /// Answers one request, with a character of the asked name, once `release` fires.
    struct StubGetBendingBuddyByNameUseCase {
        release: RefCell<Option<oneshot::Receiver<()>>>,
    }

    impl GetBendingBuddyByNameUseCase for StubGetBendingBuddyByNameUseCase {
        fn invoke<'a>(
            &'a self,
            bending_buddy_name: &'a str,
            emit: &'a mut dyn FnMut(NetworkResponseState<Vec<BendingBuddyEntity>>),
        ) -> Pin<Box<dyn Future<Output = ()> + 'a>> {
            let release = self.release.take().expect("one request is expected");
            Box::pin(async move {
                emit(NetworkResponseState::Loading);
                release.await.expect("the test releases the answer");
                emit(NetworkResponseState::Success(vec![bending_buddy(
                    bending_buddy_name,
                )]));
            })
        }
    }

    /// Runs the spawned requests until none makes progress.
    async fn settle(dom: &mut VirtualDom) {
        while tokio::time::timeout(Duration::from_millis(50), dom.wait_for_work())
            .await
            .is_ok()
        {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
    }

    fn ui_state(dom: &VirtualDom, home_view_model: HomeViewModel) -> Option<HomeUiState> {
        dom.in_scope(ScopeId::ROOT, || {
            home_view_model.bending_buddy_home_ui_state().peek().clone()
        })
    }

    /// Fails every request.
    struct SaboteurGetAllBendingBuddiesUseCase;

    impl GetAllBendingBuddiesUseCase for SaboteurGetAllBendingBuddiesUseCase {
        fn invoke<'a>(
            &'a self,
            emit: &'a mut dyn FnMut(NetworkResponseState<Vec<BendingBuddyEntity>>),
        ) -> Pin<Box<dyn Future<Output = ()> + 'a>> {
            Box::pin(async move {
                emit(NetworkResponseState::Loading);
                emit(NetworkResponseState::Error(Arc::new(io::Error::other(
                    "sabotaged request",
                ))));
            })
        }
    }

    /// A Home view model in a running app, and the sender that releases the answer of its
    /// one search by name.
    fn set_up_home_view_model(
        get_all_bending_buddies_use_case: Rc<dyn GetAllBendingBuddiesUseCase>,
    ) -> (VirtualDom, HomeViewModel, oneshot::Sender<()>) {
        let (release_search, release) = oneshot::channel();
        let mut dom = VirtualDom::new(|| rsx! {});
        dom.rebuild_in_place();
        let home_view_model = dom.in_scope(ScopeId::ROOT, || {
            HomeViewModel::new(
                get_all_bending_buddies_use_case,
                Rc::new(StubGetBendingBuddyByNameUseCase {
                    release: RefCell::new(Some(release)),
                }),
                BendingBuddyHomeUiMapperImpl,
            )
        });
        (dom, home_view_model, release_search)
    }

    async fn search(dom: &mut VirtualDom, home_view_model: HomeViewModel, text: &str) -> bool {
        let has_started = dom.in_scope(ScopeId::ROOT, || home_view_model.search(text));
        settle(dom).await;
        has_started
    }

    #[tokio::test]
    async fn when_a_new_request_starts_the_late_answer_of_the_previous_one_is_dropped() {
        let (mut dom, home_view_model, release_search) =
            set_up_home_view_model(Rc::new(StubGetAllBendingBuddiesUseCase));

        assert!(search(&mut dom, home_view_model, "Iroh").await);
        assert_eq!(ui_state(&dom, home_view_model), Some(HomeUiState::Loading));
        assert!(search(&mut dom, home_view_model, "").await);
        let is_search_cancelled = release_search.send(()).is_err();
        settle(&mut dom).await;

        assert_eq!(
            ui_state(&dom, home_view_model),
            Some(HomeUiState::Success {
                home_ui_data_list: vec![HomeUiData {
                    name: "all".to_string(),
                    image_url: String::new(),
                }],
            })
        );
        assert!(is_search_cancelled);
    }

    #[tokio::test]
    async fn when_a_request_has_succeeded_the_same_query_does_not_start_another() {
        let (mut dom, home_view_model, _release_search) =
            set_up_home_view_model(Rc::new(StubGetAllBendingBuddiesUseCase));

        assert!(search(&mut dom, home_view_model, "").await);
        assert!(!search(&mut dom, home_view_model, "").await);
    }

    #[tokio::test]
    async fn when_a_request_has_failed_the_same_query_starts_another() {
        let (mut dom, home_view_model, _release_search) =
            set_up_home_view_model(Rc::new(SaboteurGetAllBendingBuddiesUseCase));

        assert!(search(&mut dom, home_view_model, "").await);
        assert!(search(&mut dom, home_view_model, "").await);
    }

    #[tokio::test]
    async fn when_requests_fail_each_failure_is_announced_once() {
        let (mut dom, home_view_model, _release_search) =
            set_up_home_view_model(Rc::new(SaboteurGetAllBendingBuddiesUseCase));
        let take_failure_announcement = |dom: &VirtualDom| {
            dom.in_scope(ScopeId::ROOT, || {
                home_view_model.take_failure_announcement()
            })
        };
        assert!(!take_failure_announcement(&dom));

        for _ in 0..2 {
            assert!(search(&mut dom, home_view_model, "").await);

            assert!(take_failure_announcement(&dom));
            assert!(!take_failure_announcement(&dom));
        }
    }
}
