-- Definition of a record element goes to the element, a formal in an
-- association list to the port of the instantiated component, a component
-- name to the component declaration, an instantiated entity to the entity,
-- and the names of a library clause and a use clause to the library and
-- the package. A library has no defining name, so its reply is null.
-- RUN: downto serve session a.vhd b.vhd | FileCheck %s
-- CHECK: reply 1 {"range":{"end":{"character":22,"line":1},"start":{"character":21,"line":1}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 2 {"range":{"end":{"character":28,"line":5},"start":{"character":27,"line":5}},"uri":"file:///work/b.vhd"}
-- CHECK: reply 3 {"range":{"end":{"character":17,"line":5},"start":{"character":12,"line":5}},"uri":"file:///work/b.vhd"}
-- CHECK: reply 4 {"range":{"end":{"character":11,"line":3},"start":{"character":7,"line":3}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 5 {"range":{"end":{"character":9,"line":0},"start":{"character":8,"line":0}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 6 null
-- CHECK: reply 7 {"range":{"end":{"character":22,"line":3},"start":{"character":21,"line":3}},"uri":"file:///work/a.vhd"}
-- FILE: session
initialize
open b.vhd
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/b.vhd"},"position":{"line":9,"character":4}}
request 2 textDocument/definition {"textDocument":{"uri":"file:///work/b.vhd"},"position":{"line":7,"character":23}}
request 3 textDocument/definition {"textDocument":{"uri":"file:///work/b.vhd"},"position":{"line":7,"character":7}}
request 4 textDocument/definition {"textDocument":{"uri":"file:///work/b.vhd"},"position":{"line":8,"character":19}}
request 5 textDocument/definition {"textDocument":{"uri":"file:///work/b.vhd"},"position":{"line":1,"character":9}}
request 6 textDocument/definition {"textDocument":{"uri":"file:///work/b.vhd"},"position":{"line":0,"character":8}}
request 7 textDocument/definition {"textDocument":{"uri":"file:///work/b.vhd"},"position":{"line":8,"character":34}}
-- FILE: a.vhd
package p is
  type rec is record a : integer; b : bit; end record;
end package;
entity leaf is port (x : in bit); end entity;
architecture a of leaf is begin end architecture;
-- FILE: b.vhd
library work;
use work.p.all;
entity top is end entity;
architecture a of top is
  signal s : bit; signal r : rec;
  component child is port (i : in bit); end component;
begin
  u1 : child port map (i => s);
  u2 : entity work.leaf port map (x => s);
  r.a <= 1;
end architecture;
