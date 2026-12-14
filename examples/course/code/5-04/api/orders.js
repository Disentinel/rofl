const { query } = require('../lib');

function listOrders(req) {
  return query('select * from orders');
}

module.exports = { listOrders };
