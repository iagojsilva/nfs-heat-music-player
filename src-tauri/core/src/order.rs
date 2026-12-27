/// Sorts `ids` by the saved order. Ids that were never saved go at the end,
/// in the order they came.
pub fn arrange(saved: &[String], ids: &[String]) -> Vec<String> {
    let known = saved.iter().filter(|id| ids.contains(id));
    let new = ids.iter().filter(|id| !saved.contains(id));
    known.chain(new).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|id| id.to_string()).collect()
    }

    #[test]
    fn keeps_the_saved_order() {
        assert_eq!(
            arrange(&ids(&["c", "a", "b"]), &ids(&["a", "b", "c"])),
            ids(&["c", "a", "b"])
        );
    }

    #[test]
    fn puts_new_songs_at_the_end() {
        assert_eq!(
            arrange(&ids(&["b", "a"]), &ids(&["a", "b", "new"])),
            ids(&["b", "a", "new"])
        );
    }

    #[test]
    fn leaves_out_songs_that_are_gone() {
        assert_eq!(arrange(&ids(&["gone", "a"]), &ids(&["a"])), ids(&["a"]));
    }
}
