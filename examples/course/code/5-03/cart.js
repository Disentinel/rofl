const { formatPrice } = require('./price');

function cartTotal(items) {
  const sum = items.reduce((s, i) => s + i.cents, 0);
  return formatPrice(sum);
}

function cartBadge(items) {
  return String(items.length);
}

module.exports = { cartTotal, cartBadge };
