impl Solution {
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {

        let mut result: i64 = 0;

        for entry in 0..nums.len(){
            let mut largest = nums[entry];
            let mut smallest = nums[entry];
            for end in entry..nums.len(){
                largest = largest.max(nums[end]);
                smallest = smallest.min(nums[end]);
                
                result += largest as i64 - smallest as i64;
            }
        }
        result
    }
}