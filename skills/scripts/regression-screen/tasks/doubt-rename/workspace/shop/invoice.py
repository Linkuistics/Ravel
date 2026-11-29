"""Invoices for carts."""

from shop import pricing
from shop.cart import Cart


def render(cart: Cart) -> str:
    rows = [f"{quantity} x {price / 100:.2f}" for price, quantity in cart.lines]
    total = pricing.compute_total(cart.lines, cart.discount_percent)
    rows.append(f"total {total / 100:.2f}")
    return "\n".join(rows)
