use std::future::Future;
use std::rc::Rc;

use core_common::mapper::BendingBuddyMapper;
use core_common::NetworkResponseState;
use core_domain::usecase::{GetAllBendingBuddiesUseCase, GetBendingBuddyByNameUseCase};
use core_presentation::model::home::HomeUiState;
use core_presentation::strings::UNKNOWN_ERROR;
use dioxus::core::{spawn_forever, Task};
use dioxus::prelude::*;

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
            request_in_flight: CopyValue::new(None),
        }
    }

    pub fn bending_buddy_home_ui_state(&self) -> ReadSignal<Option<HomeUiState>> {
        self.bending_buddy_home_ui_state.into()
    }

    pub fn get_all_bending_buddies(&self) {
        let get_all_bending_buddies_use_case = self.get_all_bending_buddies_use_case.cloned();
        let bending_buddy_list_mapper = self.bending_buddy_list_mapper;
        let mut bending_buddy_home_ui_state = self.bending_buddy_home_ui_state;
        self.replace_request_in_flight(async move {
            get_all_bending_buddies_use_case
                .invoke(&mut |response| {
                    bending_buddy_home_ui_state.set(Some(match response {
                        NetworkResponseState::Error(_) => HomeUiState::Error {
                            message: UNKNOWN_ERROR,
                        },
                        NetworkResponseState::Loading => HomeUiState::Loading,
                        NetworkResponseState::Success(result) => HomeUiState::Success {
                            home_ui_data_list: bending_buddy_list_mapper.map(Some(result)),
                        },
                    }))
                })
                .await;
        });
    }

    pub fn get_bending_buddy_by_name(&self, bending_buddy_name: String) {
        let get_bending_buddy_by_name_use_case = self.get_bending_buddy_by_name_use_case.cloned();
        let bending_buddy_list_mapper = self.bending_buddy_list_mapper;
        let mut bending_buddy_home_ui_state = self.bending_buddy_home_ui_state;
        self.replace_request_in_flight(async move {
            get_bending_buddy_by_name_use_case
                .invoke(&bending_buddy_name, &mut |response| {
                    bending_buddy_home_ui_state.set(Some(match response {
                        NetworkResponseState::Error(_) => HomeUiState::Error {
                            message: UNKNOWN_ERROR,
                        },
                        NetworkResponseState::Loading => HomeUiState::Loading,
                        NetworkResponseState::Success(result) => HomeUiState::Success {
                            home_ui_data_list: bending_buddy_list_mapper.map(Some(result)),
                        },
                    }))
                })
                .await;
        });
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
    use std::pin::Pin;
    use std::time::Duration;

    use core_domain::entity::BendingBuddyEntity;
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

    #[tokio::test]
    async fn when_a_new_request_starts_the_late_answer_of_the_previous_one_is_dropped() {
        let (release_search, release) = oneshot::channel();
        let mut dom = VirtualDom::new(|| rsx! {});
        dom.rebuild_in_place();
        let home_view_model = dom.in_scope(ScopeId::ROOT, || {
            HomeViewModel::new(
                Rc::new(StubGetAllBendingBuddiesUseCase),
                Rc::new(StubGetBendingBuddyByNameUseCase {
                    release: RefCell::new(Some(release)),
                }),
                BendingBuddyHomeUiMapperImpl,
            )
        });

        dom.in_scope(ScopeId::ROOT, || {
            home_view_model.get_bending_buddy_by_name("Iroh".to_string())
        });
        settle(&mut dom).await;
        assert_eq!(ui_state(&dom, home_view_model), Some(HomeUiState::Loading));

        dom.in_scope(ScopeId::ROOT, || home_view_model.get_all_bending_buddies());
        settle(&mut dom).await;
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
}
