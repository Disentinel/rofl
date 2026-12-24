mod util;
use ::my_lib::{fill, shelf::Jar};
#[cfg(old)]
use util::far as near;
#[cfg(not(old))]
use util::near;

#[test]
fn by_names_brought_in() {
    assert_eq!(fill().weigh() + near(), 1);
}
#[test]
fn by_a_macro_of_the_library() {
    use my_lib::jar;
    let j: Jar = jar!();
    assert_eq!(j.weigh(), 1);
}
#[test]
fn by_the_macros_path() {
    assert_eq!(my_lib::jar!().weigh(), 1);
}
mod by_a_glob {
    use my_lib::*;
    #[test]
    fn through_a_glob() {
        assert_eq!(fill().weigh(), 1);
    }
}
mod renamed {
    use my_lib as ml;
    #[test]
    fn by_another_name() {
        assert_eq!(ml::fill().weigh(), 1);
    }
}
