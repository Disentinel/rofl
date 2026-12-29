// Runs every function of ../src and prints what happened, the text of ../expected.rofl after its header: who ran whom
// (each function says so to src/rec.rs), what a failing one gave back, and the line a panicking one panicked at.
// `cargo run > ../expected.rofl` here.  ../facts.rofl is rs_tree over ../src without rec.rs, with the Cargo.lock
// and the Cargo.toml of here beside it: the package a macro of src/macros.rs is of, and the features that are on.
use runs::{asked, asked_far, borne, chosen, builds, by_package, calls, carried, chains, drops, fails, format, generics, guarded, holders, impls, kept, kin, landed, lent, library, macros, parsers, picks, placed, only_named, own_code, places, promised, read_in, rec, said, shapes, spelled, traits, ways};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fmt::Debug;
use std::panic::{catch_unwind, set_hook, UnwindSafe};

thread_local! {
    static AT: RefCell<Option<(String, u32)>> = const { RefCell::new(None) };
}

trait Kind {
    fn kind(&self) -> Option<&'static str>;
}
impl<T, E: Debug> Kind for Result<T, E> {
    fn kind(&self) -> Option<&'static str> {
        self.is_err().then_some("err")
    }
}
impl<T> Kind for Option<T> {
    fn kind(&self) -> Option<&'static str> {
        self.is_none().then_some("none")
    }
}
macro_rules! plain { ($($t:ty),+) => { $(impl Kind for $t { fn kind(&self) -> Option<&'static str> { None } })+ } }
plain!(i64, u32, u64, usize, bool, String);

fn run<T: Kind>(name: &str, f: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(f) {
        Ok(v) => match v.kind() {
            Some(k) => println!("saw_gave(\"{name}\", {k})."),
            None => println!("saw_fine(\"{name}\")."),
        },
        Err(_) => {
            let (file, line) = AT.with(|a| a.borrow_mut().take()).unwrap();
            println!("saw_panic(\"{name}\", \"{}\", {line}).", file.rsplit('/').next().unwrap());
        }
    }
}

fn main() {
    // the loader ran what no function that ran called
    let early = rec::pairs();
    let loaded: BTreeSet<_> = early.iter().map(|p| p.0).filter(|f| early.iter().all(|p| p.1 != *f)).collect();
    set_hook(Box::new(|i| {
        let l = i.location().unwrap();
        AT.with(|a| *a.borrow_mut() = Some((l.file().to_string(), l.line())));
    }));
    println!("{}", include_str!("header.rofl").trim_end());
    loaded.iter().for_each(|f| println!("saw_load(\"{f}\")."));
    macro_rules! all { ($($m:ident :: $f:ident ( $($a:expr),* )),+ $(,)?) => { $(run(stringify!($f), || $m::$f($($a),*));)+ } }
    all!(
        calls::through_a_generic(), calls::through_a_parameter(), calls::through_deref(), calls::through_an_index(),
        calls::through_an_operator(), calls::through_the_library(), calls::through_a_const(), calls::by_name_to_the_library(),
        calls::by_name_to_the_crate(), calls::by_a_macro(), calls::through_a_trait(), calls::a_trait_on_one_type(),
        chains::impls_by_an_argument(chains::reg()), chains::an_array_and_a_slice(), chains::a_shell_read_by_a_range(),
        chains::what_a_range_cuts(), chains::what_a_number_cuts(), chains::lent_two_deep(), chains::a_walk_of_a_map(),
        chains::the_end_of_a_range(), chains::the_error_that_stays(), chains::a_pair_that_skips(), chains::kept_in_a_field(),
        chains::by_the_other_arm(), chains::piped(), chains::piped_through_a_closure(), chains::tapped(), chains::turned_into(),
        fails::passed_up(), fails::handled(), fails::nothing_there(), fails::turned(), fails::mapped(), fails::no_such_file(),
        fails::lost(), fails::unwrapped(), fails::file_unwrapped(), fails::asserted(0), fails::below(), fails::past_the_end(&[], 0),
        fails::by_zero(1, 0), fails::caught(), fails::sure(),
        fails::handed_a_failing_one(), fails::handed_a_good_one(), fails::handed_by_name(), fails::handed_a_good_one_by_name(),
        fails::handed_twice(), fails::handed_twice_and_good(),
        drops::a_local(), drops::given_back(), drops::handed_over(), drops::lent(), drops::a_part_of_it(), drops::said_out_loud(),
        drops::overwrites(), drops::behind_a_trait(), drops::collected(), drops::in_a_holder(), drops::for_a_moment(), drops::thrown_away(),
        drops::walked(), drops::held_back(), drops::pointed_at(), drops::from_a_macro(), drops::turned_into(), drops::a_half(), drops::left_early(), drops::in_one_arm(), drops::put_in(),
        carried::by_its_name_alone(), carried::given_for_a_parameter(), carried::lent_for_a_parameter(), carried::from_a_pointer(), carried::moved_out_of_a_box(), carried::put_over_the_old(),
        carried::part_of_a_walk(), carried::beside_another(), carried::said_by_the_bound(), carried::made_behind_a_trait(), carried::emptied(), carried::emptied_of_numbers(), carried::one_of_a_pair(),
        traits::an_associated_type(), traits::a_function_of_a_parameter(), traits::a_where_bound(), traits::an_impl_for_every_type(),
        traits::through_an_alias(), traits::from_the_left(), traits::by_the_right_side(), traits::by_the_right_side_again(), traits::added_in_place(),
        traits::the_rest_by_default(),
        macros::functions_it_writes(), macros::methods_it_writes(), macros::an_impl_for_each(), macros::a_macro_in_a_macro(), macros::the_arm_taken(),
        macros::an_index_of_the_crate(), macros::an_impl_of_a_generic_trait(), macros::a_macro_of_a_block(), macros::a_byte_and_a_statement(),
        macros::a_raw_name(), macros::an_impl_for_a_value(), macros::an_impl_for_a_reference(), macros::a_macro_of_another_package(),
        said::a_path_of_two_supers(), said::a_file_included(), said::a_type_in_angles(), said::a_type_renamed(), said::an_iterator_peeked(),
        said::a_closure_typed_by_what_is_declared(), said::one_impl_of_many_by_the_argument(), said::one_impl_by_a_parameter(), said::a_sum_that_may_overflow(1), said::a_trait_of_the_library_by_its_path(), said::a_name_in_the_text(), said::to_a_string(), said::a_file_two_modules_name(),
        generics::by_an_argument(), generics::through_a_second_generic(), generics::the_traits_and_not_its_own(), generics::in_a_field(),
        generics::in_a_dyn(), generics::by_an_associated_type(), generics::by_the_other_associated_type(), generics::by_what_is_put(), generics::by_an_impl_for_any(),
    );
    all!(asked::by_the_reference(), asked::a_self_with_its_type(), asked::a_trait_in_sight(), asked::one_behind_another(), asked::the_other_behind_another(), asked::a_generic_handed_by_its_name(), asked_far::a_trait_out_of_sight());
    all!(library::a_clone_derived(), library::two_compared(), library::a_default_derived(), library::a_debug_derived(), library::a_list_of_one(),
        library::found_in_a_list(), library::a_key(), library::into_a_parameter(), library::into_a_field(), library::into_what_is_given_back(),
        library::into_what_is_used_later(), library::into_by_the_caller(), library::into_a_variant(), library::parsed(), library::turned_over(),
        library::gone_over(), library::gathered(), library::looked_ahead(), library::a_closure_in_a_name(),
        builds::by_a_feature(), builds::by_the_build(), builds::by_a_glob(), builds::by_another_name(), builds::by_self_of_the_library(),
        parsers::run_by_the_library(), parsers::asked_in_a_closure());
    all!(picks::held_whole(), picks::held_by_a_reference(), picks::held_to_be_changed(), picks::read_through(),
        picks::written_through(), picks::not_seen_from_here(), picks::seen_inside(), picks::equal_over_a_parameter(),
        picks::one_of_a_row(), picks::some_of_a_row(), picks::up_to_and_with(), picks::by_what_it_gives(),
        picks::filled_later(), picks::an_impl_for_all(), picks::an_impl_for_one(), picks::a_function_in_a_field(),
        picks::handed_by_its_path(), picks::deep_in_a_field(), picks::through_a_pointer(), picks::by_self(),
        picks::an_error_of_the_library(), picks::a_byte_string(), picks::collected(), picks::taken_apart(),
        picks::from_one_macro(), picks::shown_over_a_parameter());
    all!(holders::a_box_with_its_own(), holders::a_box_of_any(), holders::a_box_behind_a_trait(), holders::a_box_lent_to_a_bound(), holders::a_value_behind_a_trait(),
        holders::equal_to_a_slice(), holders::equal_to_a_lent_text(), holders::an_iterator_joined(), holders::a_list_joined(),
        holders::a_trait_by_its_path(), holders::a_bound_of_a_reference(), holders::a_clone_of_a_parameter(), holders::a_name_of_two_things(),
        holders::an_import_switched_off(), holders::a_list_lent());
    all!(shapes::a_visitor_that_says_nothing(), shapes::a_visitor_that_stops(), shapes::a_function_for_a_filter(), shapes::a_closure_for_a_filter(),
        shapes::a_map_of_pairs(), shapes::a_trait_by_its_whole_name());
    all!(ways::a_channel_that_says_its_type(), ways::a_channel_known_by_what_is_sent(), ways::a_thread_local(), ways::a_closure_that_takes_a_slice(),
        ways::a_closure_that_takes_a_closure(), ways::given_a_value_later(), ways::what_a_scope_gives(), ways::a_name_a_macro_gives(),
        ways::a_cell_by_its_whole_name(), ways::a_type_by_its_other_name());
    all!(format::a_struct_written(), format::a_struct_read(), format::a_list_of_none(), format::a_text_that_is_no_guide(), format::a_fault_of_the_reader());
    all!(places::a_pair_for_a_parameter(), places::a_wrapper_in_a_wrapper(), places::what_it_holds_is_not_said(), places::by_how_many(),
        places::a_clone_of_its_own());
    all!(kin::by_the_supertrait(), kin::a_parameter_of_a_signature(), kin::by_the_other_s_iterator(), kin::a_field_of_what_self_is(),
        kin::an_operator_of_one_side(), kin::a_slice_and_a_cell(), kin::a_trait_s_function_on_each(), kin::filled(),
        kin::the_first_and_the_rest(), kin::a_closure_called_at_once(), kin::lent_to_be_written(), kin::owned_as(),
        kin::loaded(), kin::a_name_walked_by_itself(), kin::a_type_from_a_macro());
    all!(kept::by_a_hook(), kept::by_a_boxed_hook(), kept::by_a_table(), kept::of_an_iterator(&[1, 2]), kept::of_a_slice(&[1, 2]));
    all!(spelled::by_an_option(), spelled::by_a_pair(), spelled::on_several_lines(), spelled::by_a_hole(), spelled::past_an_if_let(),
        spelled::of_a_cow(), spelled::let_go(), spelled::set_later(), spelled::by_its_raw_parts(), spelled::by_the_cells(),
        spelled::by_what_is_given_back(), spelled::by_a_short_name(), spelled::out_of_a_boxed_feed(), spelled::past_a_bracket_in_quotes(), spelled::asked_in_matches());
    all!(borne::three_deep(), borne::a_lent_name_lent_again(1), borne::of_any_lifetime());
    all!(landed::by_what_the_holder_holds(), landed::by_self_of_the_impl(), landed::by_the_variant_it_is_put_in(),
        landed::by_the_argument_of_the_receiver(), landed::by_the_output_of_the_index(), landed::by_the_result_it_ends(),
        landed::by_a_reference_in_a_field());
    all!(guarded::borrowed_in_a_closure(), guarded::borrowed_of_a_field(), guarded::locks_a_macro_opened(), guarded::taken_out_of_a_lock(),
        guarded::bound_in_a_let_else(), guarded::let_go_by_its_holder(), guarded::wrapped_by_a_path(),
        guarded::met_through_dyn(), guarded::named_inside_a_macro());
    all!(placed::a_reference_of_a_reference(), placed::a_closure_that_gives_nothing(), placed::an_item_said_by_the_iterator(),
        placed::made_from_a_reference(), placed::made_from_a_box(), placed::a_pointer_to_read(), placed::a_pointer_to_write(),
        placed::of_the_type_the_place_says(), placed::made_from_what_a_list_holds(), placed::a_pointer_moved_on());
    all!(lent::a_slice_lent_to_be_written(), lent::a_text_out_of_a_pattern(), lent::a_key_of_a_box(), lent::a_sum_of_what_is_lent(),
        lent::by_the_other_impl(), lent::an_element_only_read(), lent::a_pair_of_a_map_it_holds());
    all!(read_in::by_the_functions_of_its_fields(), read_in::a_variant_by_hand(), read_in::a_visitor_that_gives_what_is_asked(),
        read_in::a_visitor_that_is_its_seed(), read_in::an_entry_by_the_name_of_the_trait());
    all!(by_package::a_macro_by_the_caller_s_path(), by_package::a_pointer_of_a_package(), by_package::a_value_of_a_strategy());
    all!(only_named::two_traits_of_one_word(), only_named::made_by_the_package(), only_named::read_back_by_its_name());
    all!(promised::behind_a_promise(), promised::handed_and_promised(), promised::a_function_named_with_its_type(), promised::a_walk_by_its_name(),
        promised::asked_of_a_string());
    all!(own_code::by_the_last_holder(), own_code::by_one_who_only_looks(), own_code::a_default_let_go(), own_code::shared_and_let_go(),
        own_code::written_over(), own_code::a_part_made_in_vain(), own_code::an_error_by_its_name(),
        own_code::rows_of_no_width(), own_code::each_widened(), own_code::taken_one_by_one(), own_code::what_went_well(), own_code::both_parts(), own_code::never_by_nought(), own_code::told_aloud(),
        own_code::no_word_in_it(), own_code::none_of_a_closure(), own_code::words_among(),
        own_code::not_all_are_words(), own_code::an_error_kept_in_a_block());
    all!(chosen::a_cow_beside_a_text(), chosen::an_error_by_its_whole_path(), chosen::a_text_made_owned(), chosen::a_name_that_is_no_text(), chosen::a_slice_beside_a_list(), chosen::a_box_beside_a_list(), chosen::an_operator_called_by_a_macro(), chosen::added_whole_and_lent(), chosen::by_the_bound_of_the_holder(), chosen::met_behind_its_lending(), chosen::a_walk_within_a_walk(), chosen::a_walk_promised_in_an_option(), chosen::taken_out_unchecked());
    all!(impls::compared_whole_and_lent(), impls::compared_lent_and_whole(), impls::compared_both_lent(), impls::compared_once_unwrapped(), impls::cut_by_all(), impls::cut_by_a_pair(), impls::parted_by_a_number(), impls::parted_by_a_whole_number(), impls::parted_by_a_name(), impls::turned_whole_and_lent(), impls::gathered_from_pairs(), impls::gathered_from_ones(), impls::made_for_the_type_named(), impls::the_type_s_own_first(), impls::the_trait_s_when_named());
    for (up, f) in rec::pairs() {
        println!("saw_call(\"{up}\", \"{f}\").");
    }
}
