# https://leetcode.com/problems/remove-linked-list-elements/

# Definition for singly-linked list.
# class ListNode:
#     def __init__(self, val=0, next=None):
#         self.val = val
#         self.next = next
class Solution:
    def removeElements(self, head: ListNode | None, val: int) -> ListNode | None:
        if not head:
            return None

        temp = ListNode(next=head)
        left = right = temp

        while right.next:
            right = right.next

            if right.val != val:
                left.next = right
                left = right
                continue

            left.next = None

        return temp.next
