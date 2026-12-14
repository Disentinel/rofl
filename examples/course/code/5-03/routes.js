const { cartTotal, cartBadge } = require('./cart');
const { receipt } = require('./receipt');

function getCart(req) { return cartTotal(req.items); }
function getBadge(req) { return cartBadge(req.items); }
function getReceipt(req) { return receipt(req.rows); }
function getHealth() { return 'ok'; }

module.exports = { getCart, getBadge, getReceipt, getHealth };
