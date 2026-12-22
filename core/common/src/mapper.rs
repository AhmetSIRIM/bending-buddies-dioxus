pub trait BendingBuddyMapper<Input, Output> {
    fn map(&self, input: Option<Input>) -> Output;
}

pub trait BendingBuddyListMapper<Input, Output>:
    BendingBuddyMapper<Vec<Input>, Vec<Output>>
{
}
