from shop.cart import Cart
from shop.invoice import render


def test_cart_total_applies_discount() -> None:
    cart = Cart(discount_percent=50)
    cart.add(300, 2)
    assert cart.total() == 300


def test_invoice_ends_with_total() -> None:
    cart = Cart()
    cart.add(125, 2)
    assert render(cart).splitlines()[-1] == "total 2.50"
