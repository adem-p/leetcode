impl Solution {
    pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
        let mut truth = String::new(); // we add to this when true
        for word in words{
            truth.push_str(&word);
            if !s.starts_with(&truth){
                return false;
            }
            if s == truth{
                return true;
            }
        }
        false 
    }
}