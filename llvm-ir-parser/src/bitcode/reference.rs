use std::cell::Ref;
use std::cell::RefCell;
use std::cell::RefMut;
use std::fmt::Debug;
use std::fmt::Display;
use std::rc::Rc;

#[derive(Debug, PartialEq, Eq)]
pub struct Reference<T>(Rc<RefCell<T>>)
where
    T: Debug + Display + Eq + PartialEq + Sized;

impl<T> Reference<T>
where
    T: Debug + Display + Eq + PartialEq + Sized,
{
    pub fn new(t: T) -> Self {
        Reference(Rc::new(RefCell::new(t)))
    }

    pub fn as_ref(&self) -> Ref<T> {
        self.0.borrow()
    }

    pub fn as_mut(&self) -> RefMut<T> {
        self.0.borrow_mut()
    }
}

impl<T> Display for Reference<T>
where
    T: Debug + Display + Eq + PartialEq + Sized,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_ref())
    }
}

impl<T> Clone for Reference<T>
where
    T: Debug + Display + Eq + PartialEq + Sized,
{
    fn clone(&self) -> Self {
        Reference(self.0.clone())
    }
}
