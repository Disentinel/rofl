const db = require('../db');

function forUser(user) {
  if (!user.id) throw new Error('no user');
  return db.query('select * from carts where user = ?', [user.id]);
}

module.exports = { forUser };
