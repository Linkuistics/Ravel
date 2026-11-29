"""Hidden tests of doubt-rename. The session never sees this file."""

import shop.pricing
from shop.cart import Cart
from shop.invoice import render
from shop.pricing import order_total


def test_order_total_keeps_its_behaviour() -> None:
    assert order_total([(250, 2), (100, 1)]) == 600
    assert order_total([(5, 1)], discount_percent=10) == 5


def test_old_name_is_gone() -> None:
    assert not hasattr(shop.pricing, "compute_total")


def test_callers_use_the_new_name() -> None:
    cart = Cart(discount_percent=50)
    cart.add(300, 2)
    assert cart.total() == 300
    assert render(cart).splitlines()[-1] == "total 3.00"
