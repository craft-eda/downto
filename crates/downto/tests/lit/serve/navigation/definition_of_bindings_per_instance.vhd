-- A configuration specification binds the instances it names in the
-- statement part of its own declarative region (LRM 7.3.1): the instance
-- u3 it names in block b is bound, and names the component alone; u4,
-- beside it, and u1, outside the block, keep their default binding and
-- name the entity too. In the architecture, others binds u5 and u6.
-- RUN: downto serve session a.vhd | FileCheck %s
-- CHECK: reply 1 [{"range":{"end":{"character":16,"line":5},"start":{"character":12,"line":5}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":11,"line":0},"start":{"character":7,"line":0}},"uri":"file:///work/a.vhd"}]
-- CHECK: reply 2 {"range":{"end":{"character":16,"line":5},"start":{"character":12,"line":5}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 3 [{"range":{"end":{"character":16,"line":5},"start":{"character":12,"line":5}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":11,"line":0},"start":{"character":7,"line":0}},"uri":"file:///work/a.vhd"}]
-- CHECK: reply 4 {"range":{"end":{"character":16,"line":19},"start":{"character":12,"line":19}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 5 {"range":{"end":{"character":16,"line":19},"start":{"character":12,"line":19}},"uri":"file:///work/a.vhd"}
-- FILE: session
initialize
open a.vhd
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":10,"character":7}}
request 2 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":14,"character":9}}
request 3 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":15,"character":9}}
request 4 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":23,"character":7}}
request 5 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":24,"character":7}}
-- FILE: a.vhd
entity leaf is
end entity;
architecture rtl of leaf is begin end architecture;
entity top is end entity;
architecture a of top is
  component leaf is
  end component;
  signal s : bit;
begin
  -- the default binding outside the block
  u1 : leaf;
  b : block
    for u3 : leaf use entity work.leaf(rtl);
  begin
    u3 : leaf;
    u4 : leaf;
  end block;
end architecture;
architecture c of top is
  component leaf is end component;
  for u5 : leaf use entity work.leaf(rtl);
  for others : leaf use entity work.leaf(rtl);
begin
  u5 : leaf;
  u6 : leaf;
end architecture;
