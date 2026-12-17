impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut res: Vec<i32> = Vec::new();

        for num in &nums{
            let find = target - num;
            if nums.contains(&find){
                let first_index = &nums.iter().position(|&x| x == *num);
                let index_find = &nums.iter().rposition(|&x| x == find);
                if first_index == index_find {
                    continue;
                }
                
                match first_index {
                    Some(i) => res.push(*i as i32),
                    None => println!("not in list"),
                }
                match index_find {
                    Some(i) => {
                        res.push(*i as i32);
                        return res;  
                    },
                    None => println!("not in list"),
                }

            }
        
        }
        res    
    }
}