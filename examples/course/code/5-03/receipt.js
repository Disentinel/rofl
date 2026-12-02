const price = require('./price');

function receipt(rows) {
  return rows.map((r) => r.cents).map(price.formatPrice).join('\n');
}

module.exports = { receipt };
