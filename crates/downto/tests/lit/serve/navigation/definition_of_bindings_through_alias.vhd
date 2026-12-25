-- An instance that names its component by an alias has the default binding
-- of the component the alias denotes (LRM 6.6.1, 7.3.3): definition answers
-- the alias, which the name denotes in the source, and the entity leaf, not
-- the entity la of the alias's name; references of the entity include the
-- instance. A configuration specification for the component, by either name,
-- binds the instance, which then names the alias alone (LRM 7.3.1).
-- RUN: downto serve session a.vhd | FileCheck %s
-- CHECK: reply 1 [{"range":{"end":{"character":10,"line":7},"start":{"character":8,"line":7}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":11,"line":0},"start":{"character":7,"line":0}},"uri":"file:///work/a.vhd"}]
-- CHECK: reply 2 {"range":{"end":{"character":10,"line":8},"start":{"character":8,"line":8}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 3 [{"range":{"end":{"character":10,"line":8},"start":{"character":8,"line":8}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":11,"line":0},"start":{"character":7,"line":0}},"uri":"file:///work/a.vhd"}]
-- CHECK: reply 4 [{"range":{"end":{"character":24,"line":1},"start":{"character":20,"line":1}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":36,"line":9},"start":{"character":32,"line":9}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":9,"line":11},"start":{"character":7,"line":11}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":19,"line":13},"start":{"character":17,"line":13}},"uri":"file:///work/a.vhd"}]
-- FILE: session
initialize
open a.vhd
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":11,"character":7}}
request 2 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":12,"character":7}}
request 3 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":13,"character":17}}
request 4 textDocument/references {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":0,"character":7},"context":{"includeDeclaration":false}}
-- FILE: a.vhd
entity leaf is end entity;
architecture rtl of leaf is begin end architecture;
entity la is end entity;
architecture rtl of la is begin end architecture;
entity top is end entity;
architecture a of top is
  component leaf is end component;
  alias la is leaf;
  alias lb is la;
  for u2 : leaf use entity work.leaf(rtl);
begin
  u1 : la;
  u2 : lb;
  u3 : component lb;
end architecture;
