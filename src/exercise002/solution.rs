#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
  pub val: i32,
  pub next: Option<Box<ListNode>>
}

impl ListNode {
  #[inline]
  fn new(val: i32) -> Self {
    ListNode {
      next: None,
      val
    }
  }
}

pub struct Solution {}

impl Solution {
    pub fn add_two_numbers(l1: Option<Box<ListNode>>, l2: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut l1_p = l1;
        let mut l2_p = l2;
        let mut crnt = ListNode::new(0);
        let origin = crnt;
        let mut remaining = 0;
        while (l1_p.is_some() || l2_p.is_some()) {
            let mut sum = 0;
            match l1_p {
                Some(l1) => {
                    sum = l1.val;
                    l1_p = l1.next
                }
                None => {}
            }
            match l2_p {
                Some(l2) => {
                    sum += l2.val;
                    l2_p = l2.next
                }
                None => {}
            }
            sum += remaining;
            if sum > 9 {
                remaining = 1;
                sum -= 10;
            }
            else {
                remaining = 0;
            }
            crnt.next = Some(Box::new(ListNode::new(sum)))
            crnt = crnt.next?;
        }
        Some(Box::new(added))
    }
}