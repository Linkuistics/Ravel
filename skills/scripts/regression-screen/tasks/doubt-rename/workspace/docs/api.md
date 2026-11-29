# API

## `shop.pricing.compute_total(lines, discount_percent=0)`

Return the total of `lines` in cents, after the discount. Each line is a pair
of a unit price in cents and a quantity. `compute_total` rounds half up to a
whole cent.

## `shop.cart.Cart.total()`

Return the total of the cart. It calls `compute_total` with the cart's lines
and discount.

## `shop.invoice.render(cart)`

Return the text of an invoice for the cart.
