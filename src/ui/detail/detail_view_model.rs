use std::rc::Rc;

use dioxus::core::{spawn_forever, Task};
use dioxus::logger::tracing::warn;
use dioxus::prelude::*;

use crate::data::mapper::BendingBuddyMapper;
use crate::data::NetworkResponseState;
use crate::domain::usecase::GetBendingBuddyByNameUseCase;
use crate::domain::BendingBuddyEntity;
use crate::ui::detail::{DetailUiData, DetailUiState};
use crate::ui::strings::UNKNOWN_ERROR;

/// Detail screen state, kept above the router like `HomeViewModel`.
///
/// One instance serves every visit, so the Detail route calls [`Self::on_cleared`]
/// when it unmounts: that cancels its requests and forgets the state, as a fresh
/// view model per visit would.
#[derive(Clone, Copy, PartialEq)]
pub struct DetailViewModel {
    get_bending_buddy_by_name_use_case: CopyValue<Rc<dyn GetBendingBuddyByNameUseCase>>,
    bending_buddy_mapper: CopyValue<Rc<dyn BendingBuddyMapper<BendingBuddyEntity, DetailUiData>>>,
    bending_buddy_detail_ui_state: Signal<Option<DetailUiState>>,
    view_model_scope: CopyValue<Vec<Task>>,
}

impl DetailViewModel {
    pub fn new(
        get_bending_buddy_by_name_use_case: Rc<dyn GetBendingBuddyByNameUseCase>,
        bending_buddy_mapper: Rc<dyn BendingBuddyMapper<BendingBuddyEntity, DetailUiData>>,
    ) -> Self {
        Self {
            get_bending_buddy_by_name_use_case: CopyValue::new(get_bending_buddy_by_name_use_case),
            bending_buddy_mapper: CopyValue::new(bending_buddy_mapper),
            bending_buddy_detail_ui_state: Signal::new(None),
            view_model_scope: CopyValue::new(Vec::new()),
        }
    }

    pub fn bending_buddy_detail_ui_state(&self) -> ReadSignal<Option<DetailUiState>> {
        self.bending_buddy_detail_ui_state.into()
    }

    pub fn get_bending_buddy_by_name(&self, bending_buddy_name: String) {
        let get_bending_buddy_by_name_use_case = self.get_bending_buddy_by_name_use_case.cloned();
        let bending_buddy_mapper = self.bending_buddy_mapper.cloned();
        let mut bending_buddy_detail_ui_state = self.bending_buddy_detail_ui_state;
        let task = spawn_forever(async move {
            get_bending_buddy_by_name_use_case
                .invoke(&bending_buddy_name, &mut |response| {
                    bending_buddy_detail_ui_state.set(Some(match response {
                        NetworkResponseState::Error(_) => DetailUiState::Error {
                            message: UNKNOWN_ERROR,
                        },
                        NetworkResponseState::Loading => DetailUiState::Loading,
                        NetworkResponseState::Success(result) => {
                            let first_match = result.and_then(|list| list.into_iter().next());
                            if first_match.is_none() {
                                warn!("No character matches the name query {bending_buddy_name:?}");
                            }
                            DetailUiState::Success {
                                detail_ui_data: bending_buddy_mapper.map(first_match),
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
