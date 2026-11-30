# https://leetcode.com/problems/apply-discount-every-n-orders/

class Cashier:

    def __init__(self, n: int, discount: int, products: list[int], prices: list[int]):
        self.n = n
        self.discount = discount

        self.prod_price = {k: v for k, v in zip(products, prices)}
        self.counter = 0

    def getBill(self, product: list[int], amount: list[int]) -> float:
        self.counter += 1
        bill = 0

        for i in range(len(product)):
            bill += self.prod_price[product[i]] * amount[i]

        if self.counter % self.n == 0:
            bill *= (100 - self.discount) / 100

        return bill


# Your Cashier object will be instantiated and called as such:
# obj = Cashier(n, discount, products, prices)
# param_1 = obj.getBill(product,amount)
