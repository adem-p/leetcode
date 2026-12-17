impl Solution {
    pub fn is_palindrome(x: i32) -> bool {
        //base cases
        let num_as_string = x.to_string(); // 121 --> "121"
        let bytes = num_as_string.as_bytes(); // é

        let mut left = 0;
        let mut right = bytes.len() - 1;

        while (left < right){
            if bytes[left] != bytes[right]{
                return false;
            }         
            left += 1;
            right -= 1
        }
        true
   
    }
}