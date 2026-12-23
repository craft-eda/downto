-- A configuration specification binds an instance only when it names the
-- instance's component declaration (LRM 7.3.1): pa and pb each declare a
-- component leaf, the specification names pa's, so the instances of pb's
-- leaf keep their default binding and name the entity too, while u1, an
-- instance of pa's leaf, names its component alone.
-- RUN: downto serve session a.vhd | FileCheck %s
-- CHECK: reply 1 {"range":{"end":{"character":16,"line":3},"start":{"character":12,"line":3}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 2 [{"range":{"end":{"character":16,"line":6},"start":{"character":12,"line":6}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":11,"line":0},"start":{"character":7,"line":0}},"uri":"file:///work/a.vhd"}]
-- CHECK: reply 3 [{"range":{"end":{"character":16,"line":6},"start":{"character":12,"line":6}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":11,"line":0},"start":{"character":7,"line":0}},"uri":"file:///work/a.vhd"}]
-- FILE: session
initialize
open a.vhd
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":12,"character":15}}
request 2 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":13,"character":15}}
request 3 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":14,"character":25}}
-- FILE: a.vhd
entity leaf is end entity;
architecture one of leaf is begin end architecture;
package pa is
  component leaf is end component;
end package;
package pb is
  component leaf is end component;
end package;
entity top is end entity;
architecture a of top is
  for all : work.pa.leaf use entity work.leaf(one);
begin
  u1 : work.pa.leaf;
  u2 : work.pb.leaf;
  u5 : component work.pb.leaf;
end architecture;
