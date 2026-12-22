def total(prices, discount_percent):
    """The sum of the prices, with a discount in percent taken off."""
    subtotal = sum(prices)
    return subtotal - subtotal * discount_percent        # 10 means ten percent
