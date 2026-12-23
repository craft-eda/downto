-- A file named in two libraries is analysed once per library, and a name
-- in it denotes, at one position, what it denotes in either: here work.q
-- is a different package in each library, so definition at k answers both
-- constants, definition at q both packages, and references at either
-- constant list the use.
-- RUN: downto serve session l1=a.vhd l2=a.vhd l1=q1.vhd l2=q2.vhd | FileCheck %s
-- CHECK: reply 1 [{"range":{"end":{"character":12,"line":1},"start":{"character":11,"line":1}},"uri":"file:///work/q1.vhd"},{"range":{"end":{"character":12,"line":1},"start":{"character":11,"line":1}},"uri":"file:///work/q2.vhd"}]
-- CHECK: reply 2 [{"range":{"end":{"character":34,"line":1},"start":{"character":33,"line":1}},"uri":"file:///work/a.vhd"}]
-- CHECK: reply 3 [{"range":{"end":{"character":34,"line":1},"start":{"character":33,"line":1}},"uri":"file:///work/a.vhd"}]
-- CHECK: reply 4 [{"range":{"end":{"character":9,"line":0},"start":{"character":8,"line":0}},"uri":"file:///work/q1.vhd"},{"range":{"end":{"character":9,"line":0},"start":{"character":8,"line":0}},"uri":"file:///work/q2.vhd"}]
-- FILE: session
initialize
open a.vhd
open q1.vhd
open q2.vhd
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":1,"character":34}}
request 2 textDocument/references {"textDocument":{"uri":"file:///work/q1.vhd"},"position":{"line":1,"character":11},"context":{"includeDeclaration":false}}
request 3 textDocument/references {"textDocument":{"uri":"file:///work/q2.vhd"},"position":{"line":1,"character":11},"context":{"includeDeclaration":false}}
request 4 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":1,"character":32}}
-- FILE: a.vhd
package u is
  constant c : integer := work.q.k;
end package;
-- FILE: q1.vhd
package q is
  constant k : integer := 1;
end package;
-- FILE: q2.vhd
package q is
  constant k : integer := 2;
end package;
