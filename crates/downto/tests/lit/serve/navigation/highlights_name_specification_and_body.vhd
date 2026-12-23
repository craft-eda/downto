-- Document highlights of a subprogram are its declaration, the name of
-- the body completing it and every call in the document; a homograph with
-- another profile is a different declaration and is not highlighted. The
-- name of the package body likewise names the package.
-- RUN: downto serve session a.vhd | FileCheck %s
-- CHECK: reply 1 [{"kind":1,"range":{"end":{"character":12,"line":2},"start":{"character":11,"line":2}}},{"kind":1,"range":{"end":{"character":12,"line":6},"start":{"character":11,"line":6}}},{"kind":1,"range":{"end":{"character":27,"line":8},"start":{"character":26,"line":8}}},{"kind":1,"range":{"end":{"character":34,"line":8},"start":{"character":33,"line":8}}}]
-- CHECK: reply 2 [{"range":{"end":{"character":12,"line":6},"start":{"character":11,"line":6}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":27,"line":8},"start":{"character":26,"line":8}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":34,"line":8},"start":{"character":33,"line":8}},"uri":"file:///work/a.vhd"}]
-- CHECK: reply 3 {"range":{"end":{"character":9,"line":0},"start":{"character":8,"line":0}},"uri":"file:///work/a.vhd"}
-- FILE: session
initialize
open a.vhd
request 1 textDocument/documentHighlight {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":6,"character":11}}
request 2 textDocument/references {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":2,"character":11},"context":{"includeDeclaration":false}}
request 3 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":5,"character":13}}
-- FILE: a.vhd
package p is
  constant c0 : integer := 1;
  function g(x : integer) return integer;
  function g(x : bit) return bit;
end package;
package body p is
  function g(x : integer) return integer is begin return x; end function;
  function g(x : bit) return bit is begin return g(x); end function;
  constant c : integer := g(2) + g(c0);
end package body;
