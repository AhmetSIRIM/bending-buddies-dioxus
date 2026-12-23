use std::rc::Rc;

use core_common::mapper::BendingBuddyMapper;
use core_common::NetworkResponseState;
use core_domain::entity::BendingBuddyEntity;
use core_domain::usecase::GetBendingBuddyByNameUseCase;
use core_presentation::model::detail::DetailUiState;
use core_presentation::strings::UNKNOWN_ERROR;
use core_presentation::utility::search_extensions::SearchExtensions;
use dioxus::core::{spawn_forever, Task};
use dioxus::logger::tracing::warn;
use dioxus::prelude::*;

use crate::BendingBuddyDetailUiMapperImpl;

/// Detail screen state, kept above the router like `HomeViewModel`.
///
/// One instance serves every visit, so the Detail route calls [`Self::on_cleared`]
/// when it unmounts: that cancels its requests and forgets the state, as a fresh
/// view model per visit would.
#[derive(Clone, Copy, PartialEq)]
pub struct DetailViewModel {
    get_bending_buddy_by_name_use_case: CopyValue<Rc<dyn GetBendingBuddyByNameUseCase>>,
    bending_buddy_mapper: BendingBuddyDetailUiMapperImpl,
    bending_buddy_detail_ui_state: Signal<Option<DetailUiState>>,
    view_model_scope: CopyValue<Vec<Task>>,
}

impl DetailViewModel {
    pub fn new(
        get_bending_buddy_by_name_use_case: Rc<dyn GetBendingBuddyByNameUseCase>,
        bending_buddy_mapper: BendingBuddyDetailUiMapperImpl,
    ) -> Self {
        Self {
            get_bending_buddy_by_name_use_case: CopyValue::new(get_bending_buddy_by_name_use_case),
            bending_buddy_mapper,
            bending_buddy_detail_ui_state: Signal::new(None),
            view_model_scope: CopyValue::new(Vec::new()),
        }
    }

    pub fn bending_buddy_detail_ui_state(&self) -> ReadSignal<Option<DetailUiState>> {
        self.bending_buddy_detail_ui_state.into()
    }

    /// Shows the character whose full name is `bending_buddy_name`. The API does not match
    /// every full name, so it is asked for the first word only.
    pub fn get_bending_buddy_by_name(&self, bending_buddy_name: String) {
        let name_query = bending_buddy_name.trim_whitespace_after_space();
        let get_bending_buddy_by_name_use_case = self.get_bending_buddy_by_name_use_case.cloned();
        let bending_buddy_mapper = self.bending_buddy_mapper;
        let mut bending_buddy_detail_ui_state = self.bending_buddy_detail_ui_state;
        let task = spawn_forever(async move {
            get_bending_buddy_by_name_use_case
                .invoke(&name_query, &mut |response| {
                    bending_buddy_detail_ui_state.set(Some(match response {
                        NetworkResponseState::Error(_) => DetailUiState::Error {
                            message: UNKNOWN_ERROR,
                        },
                        NetworkResponseState::Loading => DetailUiState::Loading,
                        NetworkResponseState::Success(result) => {
                            match select_by_full_name(result, &bending_buddy_name) {
                                Some(bending_buddy) => DetailUiState::Success {
                                    detail_ui_data: bending_buddy_mapper.map(Some(bending_buddy)),
                                },
                                None => {
                                    warn!("The answer to {name_query:?} has no {bending_buddy_name:?}");
                                    DetailUiState::Error {
                                        message: UNKNOWN_ERROR,
                                    }
                                }
                            }
                        }
                    }))
                })
                .await;
        });
        let mut view_model_scope = self.view_model_scope;
        view_model_scope.write().push(task);
    }

    pub fn on_cleared(&self) {
        let mut view_model_scope = self.view_model_scope;
        for task in view_model_scope.write().drain(..) {
            task.cancel();
        }
        let mut bending_buddy_detail_ui_state = self.bending_buddy_detail_ui_state;
        bending_buddy_detail_ui_state.set(None);
    }
}

fn select_by_full_name(
    bending_buddies: Vec<BendingBuddyEntity>,
    full_name: &str,
) -> Option<BendingBuddyEntity> {
    bending_buddies
        .into_iter()
        .find(|bending_buddy| bending_buddy.name == full_name)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::future::Future;
    use std::pin::Pin;
    use std::time::Duration;

    use core_presentation::model::detail::DetailUiData;

    use super::*;

    const IROH: &str = "Iroh";
    const IROH_THE_GENERAL: &str = "Iroh (United Forces general)";

    fn bending_buddy(name: &str) -> BendingBuddyEntity {
        BendingBuddyEntity {
            name: name.to_string(),
            image_url: format!("image of {name}"),
            affiliation: format!("affiliation of {name}"),
        }
    }

    #[test]
    fn when_two_names_share_a_first_word_each_full_name_selects_its_own_character() {
        for answer in [[IROH, IROH_THE_GENERAL], [IROH_THE_GENERAL, IROH]] {
            for full_name in [IROH, IROH_THE_GENERAL] {
                let bending_buddies = answer.map(bending_buddy).to_vec();

                assert_eq!(
                    select_by_full_name(bending_buddies, full_name),
                    Some(bending_buddy(full_name)),
                    "answer: {answer:?}"
                );
            }
        }
    }

    #[test]
    fn when_no_name_equals_the_full_name_nothing_is_selected() {
        let bending_buddies = vec![bending_buddy(IROH_THE_GENERAL)];

        assert_eq!(select_by_full_name(bending_buddies, IROH), None);
        assert_eq!(select_by_full_name(Vec::new(), IROH), None);
    }

    /// Answers every request with `bending_buddies` and records the names asked for.
    struct MockGetBendingBuddyByNameUseCase {
        bending_buddies: Vec<BendingBuddyEntity>,
        asked_names: RefCell<Vec<String>>,
    }

    impl GetBendingBuddyByNameUseCase for MockGetBendingBuddyByNameUseCase {
        fn invoke<'a>(
            &'a self,
            bending_buddy_name: &'a str,
            emit: &'a mut dyn FnMut(NetworkResponseState<Vec<BendingBuddyEntity>>),
        ) -> Pin<Box<dyn Future<Output = ()> + 'a>> {
            Box::pin(async move {
                self.asked_names
                    .borrow_mut()
                    .push(bending_buddy_name.to_string());
                emit(NetworkResponseState::Loading);
                emit(NetworkResponseState::Success(self.bending_buddies.clone()));
            })
        }
    }

    /// Opens `full_name` in a view model whose requests are answered with a character for
    /// each of `answered_names`. Returns the names asked for and the final state.
    async fn open_detail(
        full_name: &str,
        answered_names: &[&str],
    ) -> (Vec<String>, Option<DetailUiState>) {
        let use_case = Rc::new(MockGetBendingBuddyByNameUseCase {
            bending_buddies: answered_names
                .iter()
                .map(|name| bending_buddy(name))
                .collect(),
            asked_names: RefCell::default(),
        });
        let mut dom = VirtualDom::new(|| rsx! {});
        dom.rebuild_in_place();
        let detail_view_model = dom.in_scope(ScopeId::ROOT, || {
            let detail_view_model =
                DetailViewModel::new(use_case.clone(), BendingBuddyDetailUiMapperImpl);
            detail_view_model.get_bending_buddy_by_name(full_name.to_string());
            detail_view_model
        });
        // Runs the spawned request until it makes no more progress.
        while tokio::time::timeout(Duration::from_millis(50), dom.wait_for_work())
            .await
            .is_ok()
        {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
        let state = dom.in_scope(ScopeId::ROOT, || {
            detail_view_model
                .bending_buddy_detail_ui_state()
                .peek()
                .clone()
        });
        let asked_names = use_case.asked_names.take();
        (asked_names, state)
    }

    #[tokio::test]
    async fn when_the_answer_has_the_full_name_its_character_is_shown() {
        let (asked_names, state) = open_detail(IROH_THE_GENERAL, &[IROH, IROH_THE_GENERAL]).await;

        assert_eq!(asked_names, [IROH]);
        assert_eq!(
            state,
            Some(DetailUiState::Success {
                detail_ui_data: DetailUiData {
                    name: Some(IROH_THE_GENERAL.to_string()),
                    affiliation: Some(format!("affiliation of {IROH_THE_GENERAL}")),
                    image_url: Some(format!("image of {IROH_THE_GENERAL}")),
                },
            })
        );
    }

    #[tokio::test]
    async fn when_the_answer_lacks_the_full_name_an_error_is_shown() {
        let (asked_names, state) = open_detail(IROH_THE_GENERAL, &[IROH]).await;

        assert_eq!(asked_names, [IROH]);
        assert_eq!(
            state,
            Some(DetailUiState::Error {
                message: UNKNOWN_ERROR,
            })
        );
    }
}
