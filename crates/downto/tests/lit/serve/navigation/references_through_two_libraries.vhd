-- A file named in two libraries is one document: references at its
-- declaration list the uses through either library, as definition at each
-- use goes to that declaration.
-- RUN: downto serve session l1=a.vhd l2=a.vhd b.vhd | FileCheck %s
-- CHECK: reply 1 {"range":{"end":{"character":12,"line":1},"start":{"character":11,"line":1}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 2 [{"range":{"end":{"character":33,"line":3},"start":{"character":32,"line":3}},"uri":"file:///work/b.vhd"},{"range":{"end":{"character":33,"line":4},"start":{"character":32,"line":4}},"uri":"file:///work/b.vhd"}]
-- CHECK: reply 3 [{"range":{"end":{"character":12,"line":1},"start":{"character":11,"line":1}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":33,"line":3},"start":{"character":32,"line":3}},"uri":"file:///work/b.vhd"},{"range":{"end":{"character":33,"line":4},"start":{"character":32,"line":4}},"uri":"file:///work/b.vhd"}]
-- CHECK: reply 4 [{"kind":1,"range":{"end":{"character":33,"line":3},"start":{"character":32,"line":3}}},{"kind":1,"range":{"end":{"character":33,"line":4},"start":{"character":32,"line":4}}}]
-- FILE: session
initialize
open b.vhd
open a.vhd
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/b.vhd"},"position":{"line":4,"character":32}}
request 2 textDocument/references {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":1,"character":11},"context":{"includeDeclaration":false}}
request 3 textDocument/references {"textDocument":{"uri":"file:///work/b.vhd"},"position":{"line":3,"character":32},"context":{"includeDeclaration":true}}
request 4 textDocument/documentHighlight {"textDocument":{"uri":"file:///work/b.vhd"},"position":{"line":3,"character":32}}
-- FILE: a.vhd
package p is
  constant k : integer := 1;
end package;
-- FILE: b.vhd
library l1, l2;
entity e is end entity;
architecture x of e is
  constant u1 : integer := l1.p.k;
  constant u2 : integer := l2.p.k;
begin end architecture;
