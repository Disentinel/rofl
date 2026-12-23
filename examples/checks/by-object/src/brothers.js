class Dialect {
  constructor(client) { this.client = client; }
  again() { return new this.constructor(this.client); }
  run() { return this.client.query(); }
}
class Pg extends Dialect { constructor(client) { super(client); this.kind = 'pg'; } }
class Lite extends Dialect {}
class PgClient { query() { return 1; } }
class LiteClient { query() { return 2; } }
const pg = new Pg(new PgClient());
pg.client.query();
pg.again().client.query();
const lite = new Lite(new LiteClient());
lite.client.query();
