/// Replies to an input with `(answer, is_goodbye)`.
pub type ReplyFn = dyn Fn(&str) -> (String, bool) + Send + Sync;

pub struct Talk {
    pub reply_fn: Box<ReplyFn>,
}

impl Talk {
    pub fn new<F>(reply_fn: F) -> Self
    where
        F: Fn(&str) -> (String, bool) + Send + Sync + 'static,
    {
        Talk {
            reply_fn: Box::new(reply_fn),
        }
    }

    pub fn reply(&self, input: &str) -> (String, bool) {
        (self.reply_fn)(input)
    }
}

#[cfg(test)]
mod tests {
    use super::Talk;

    #[test]
    fn talk_delegates_to_reply_fn() {
        let talk = Talk::new(|input| (input.to_uppercase(), input == "bye"));
        assert_eq!(talk.reply("hi"), ("HI".to_string(), false));
        assert_eq!(talk.reply("bye"), ("BYE".to_string(), true));
    }

    #[test]
    fn talk_works_with_real_responder() {
        let talk = Talk::new(crate::talk::reply);
        let (_, is_goodbye) = talk.reply("goodbye");
        assert!(is_goodbye);
    }
}
