const carts = require('../services/carts');

function getCart(req) {
  return carts.forUser(req.user);
}

module.exports = { getCart };
