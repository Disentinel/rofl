const db = require('./db');

function deleteOldCarts(days) {
  return db.remove('carts', { olderThan: days });
}

function rebuildIndex() {
  return db.reindex('products');
}

function sendDigest() {
  return db.read('orders');
}

module.exports = { nightly: [deleteOldCarts, rebuildIndex] };
