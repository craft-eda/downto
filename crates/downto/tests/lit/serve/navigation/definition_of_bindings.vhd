-- An instance of a component that no configuration specification binds
-- names, beside the component, the entity of its default binding:
-- definition answers both, and references of the entity include the
-- instance. Where a configuration specification binds the component, the
-- instance names the component alone, and the binding indication names
-- the entity and architecture it binds. In a configuration declaration,
-- the block configuration names the architecture, the component
-- configuration the instance label and the component, and its binding
-- indication the entity.
-- RUN: downto serve session a.vhd | FileCheck %s
-- CHECK: reply 1 [{"range":{"end":{"character":16,"line":6},"start":{"character":12,"line":6}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":11,"line":0},"start":{"character":7,"line":0}},"uri":"file:///work/a.vhd"}]
-- CHECK: reply 2 [{"range":{"end":{"character":24,"line":3},"start":{"character":20,"line":3}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":11,"line":11},"start":{"character":7,"line":11}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":36,"line":17},"start":{"character":32,"line":17}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":38,"line":24},"start":{"character":34,"line":24}},"uri":"file:///work/a.vhd"}]
-- CHECK: reply 3 {"range":{"end":{"character":16,"line":14},"start":{"character":12,"line":14}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 4 {"range":{"end":{"character":4,"line":20},"start":{"character":2,"line":20}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 5 {"range":{"end":{"character":11,"line":0},"start":{"character":7,"line":0}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 6 {"range":{"end":{"character":16,"line":3},"start":{"character":13,"line":3}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 7 {"range":{"end":{"character":14,"line":5},"start":{"character":13,"line":5}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 8 {"range":{"end":{"character":4,"line":11},"start":{"character":2,"line":11}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 9 {"range":{"end":{"character":16,"line":6},"start":{"character":12,"line":6}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 10 {"range":{"end":{"character":11,"line":0},"start":{"character":7,"line":0}},"uri":"file:///work/a.vhd"}
-- FILE: session
initialize
open a.vhd
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":11,"character":7}}
request 2 textDocument/references {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":0,"character":7},"context":{"includeDeclaration":false}}
request 3 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":20,"character":7}}
request 4 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":17,"character":6}}
request 5 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":17,"character":32}}
request 6 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":17,"character":37}}
request 7 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":23,"character":6}}
request 8 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":24,"character":8}}
request 9 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":24,"character":13}}
request 10 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":24,"character":34}}
-- FILE: a.vhd
entity leaf is
  port (x : in bit);
end entity;
architecture rtl of leaf is begin end architecture;
entity top is end entity;
architecture a of top is
  component leaf is
    port (x : in bit);
  end component;
  signal s : bit;
begin
  u0 : leaf port map (x => s);
end architecture;
architecture b of top is
  component leaf is
    port (x : in bit);
  end component;
  for u1 : leaf use entity work.leaf(rtl);
  signal s : bit;
begin
  u1 : leaf port map (x => s);
end architecture;
configuration c of top is
  for a
    for u0 : leaf use entity work.leaf;
    end for;
  end for;
end configuration;
