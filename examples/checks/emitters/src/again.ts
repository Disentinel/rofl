// a call a function makes whatever happens does not run that function, or it would never end: of two answers the other is left
interface Loads { load_net(name: string): void; }
class Wire implements Loads { load_net(name: string) { fetch(name); } }
class Passes implements Loads { constructor(private readonly under: Loads) {} load_net(name: string) { this.under.load_net(name); } }
export function loadDeep_net() { new Passes(new Passes(new Wire())).load_net('/deep'); }
// one made only sometimes may well be of itself, and what runs then is open
function send_net(name: string) { fetch(name); }
interface Posts { post_open(name: string): void; }
class Post implements Posts { post_open = send_net; }
class Seldom implements Posts { constructor(private readonly under: Posts) {} post_open(name: string) { if (name) { this.under.post_open(name); } } }
export function postDeep_open() { new Seldom(new Seldom(new Post())).post_open('/seldom'); }
interface Rings { ring_open(name: string): void; }
class Ring implements Rings { ring_open = send_net; }
class Early implements Rings { constructor(private readonly under: Rings) {} ring_open(name: string) { if (!name) { return; } this.under.ring_open(name); } }
export function ringDeep_open() { new Early(new Early(new Ring())).ring_open('/early'); }
// nor is one of three left alone
interface Tells { tell_open(name: string): void; }
function print_stdout(name: string) { console.log(name); }
class Told implements Tells { tell_open = send_net; }
class Written implements Tells { tell_open = print_stdout; }
class Hands implements Tells { constructor(private readonly under: Tells) {} tell_open(name: string) { this.under.tell_open(name); } }
export function tellBoth_none() { return [new Hands(new Told()), new Hands(new Hands(new Written()))]; }
