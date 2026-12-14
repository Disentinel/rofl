function remove(table, where) { return { table, where }; }
function reindex(table) { return { table }; }
function read(table) { return { table }; }
module.exports = { remove, reindex, read };
