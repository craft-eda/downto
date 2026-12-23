-- The name in an alias declaration with a signature denotes the one
-- subprogram the signature selects, so definition there goes to it alone;
-- a call through the alias is an occurrence of the alias, whose
-- definition is the alias declaration.
-- RUN: downto serve session a.vhd | FileCheck %s
-- CHECK: reply 1 {"range":{"end":{"character":12,"line":2},"start":{"character":11,"line":2}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 2 {"range":{"end":{"character":10,"line":3},"start":{"character":8,"line":3}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 3 [{"range":{"end":{"character":24,"line":4},"start":{"character":22,"line":4}},"uri":"file:///work/a.vhd"}]
-- CHECK: reply 4 {"contents":{"kind":"plaintext","value":"alias work.p.fb : work.p.f[2] [std.standard.bit return std.standard.bit]"},"range":{"end":{"character":24,"line":4},"start":{"character":22,"line":4}}}
-- FILE: session
initialize
open a.vhd
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":3,"character":14}}
request 2 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":4,"character":22}}
request 3 textDocument/references {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":3,"character":8},"context":{"includeDeclaration":false}}
request 4 textDocument/hover {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":4,"character":22}}
-- FILE: a.vhd
package p is
  function f(x : integer) return integer;
  function f(x : bit) return bit;
  alias fb is f [bit return bit];
  constant c : bit := fb('1');
end package;
