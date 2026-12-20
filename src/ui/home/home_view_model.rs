use std::rc::Rc;

use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::data::mapper::BendingBuddyListMapper;
use crate::data::NetworkResponseState;
use crate::domain::usecase::GetAllBendingBuddiesUseCase;
use crate::domain::BendingBuddyEntity;
use crate::ui::home::{HomeUiData, HomeUiState};
use crate::ui::strings::UNKNOWN_ERROR;

/// Home screen state that outlives the Home route, which unmounts on navigation.
///
/// Requests run on the root scope, so leaving the route does not cancel them.
#[derive(Clone, Copy, PartialEq)]
pub struct HomeViewModel {
    get_all_bending_buddies_use_case: CopyValue<Rc<dyn GetAllBendingBuddiesUseCase>>,
    bending_buddy_list_mapper:
        CopyValue<Rc<dyn BendingBuddyListMapper<BendingBuddyEntity, HomeUiData>>>,
    bending_buddy_home_ui_state: Signal<Option<HomeUiState>>,
}

impl HomeViewModel {
    pub fn new(
        get_all_bending_buddies_use_case: Rc<dyn GetAllBendingBuddiesUseCase>,
        bending_buddy_list_mapper: Rc<dyn BendingBuddyListMapper<BendingBuddyEntity, HomeUiData>>,
    ) -> Self {
        let home_view_model = Self {
            get_all_bending_buddies_use_case: CopyValue::new(get_all_bending_buddies_use_case),
            bending_buddy_list_mapper: CopyValue::new(bending_buddy_list_mapper),
            bending_buddy_home_ui_state: Signal::new(None),
        };
        home_view_model.get_all_bending_buddies();
        home_view_model
    }

    pub fn bending_buddy_home_ui_state(&self) -> ReadSignal<Option<HomeUiState>> {
        self.bending_buddy_home_ui_state.into()
    }

    pub fn get_all_bending_buddies(&self) {
        let get_all_bending_buddies_use_case = self.get_all_bending_buddies_use_case.cloned();
        let bending_buddy_list_mapper = self.bending_buddy_list_mapper.cloned();
        let mut bending_buddy_home_ui_state = self.bending_buddy_home_ui_state;
        spawn_forever(async move {
            get_all_bending_buddies_use_case
                .invoke(&mut |response| {
                    bending_buddy_home_ui_state.set(Some(match response {
                        NetworkResponseState::Error(_) => HomeUiState::Error {
                            message: UNKNOWN_ERROR,
                        },
                        NetworkResponseState::Loading => HomeUiState::Loading,
                        NetworkResponseState::Success(result) => HomeUiState::Success {
                            home_ui_data_list: bending_buddy_list_mapper.map(result),
                        },
                    }))
                })
                .await;
        });
    }
}
