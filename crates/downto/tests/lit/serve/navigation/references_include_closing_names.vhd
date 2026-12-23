-- A name repeated at the end of a construct is an occurrence of the
-- declaration it closes: references of an entity, a record type, a
-- function and a process, loop or generate label include the closing
-- names, and definition at a closing name goes to the name it repeats,
-- the package's at the end of a package body.
-- RUN: downto serve session a.vhd | FileCheck %s
-- CHECK: reply 1 [{"range":{"end":{"character":24,"line":8},"start":{"character":23,"line":8}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":19,"line":9},"start":{"character":18,"line":9}},"uri":"file:///work/a.vhd"}]
-- CHECK: reply 2 [{"range":{"end":{"character":40,"line":1},"start":{"character":39,"line":1}},"uri":"file:///work/a.vhd"}]
-- CHECK: reply 3 [{"range":{"end":{"character":12,"line":5},"start":{"character":11,"line":5}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":61,"line":5},"start":{"character":60,"line":5}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":12,"line":15},"start":{"character":11,"line":15}},"uri":"file:///work/a.vhd"}]
-- CHECK: reply 4 {"range":{"end":{"character":9,"line":0},"start":{"character":8,"line":0}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 5 [{"range":{"end":{"character":16,"line":18},"start":{"character":14,"line":18}},"uri":"file:///work/a.vhd"}]
-- CHECK: reply 6 [{"range":{"end":{"character":15,"line":16},"start":{"character":13,"line":16}},"uri":"file:///work/a.vhd"}]
-- CHECK: reply 7 [{"kind":1,"range":{"end":{"character":4,"line":19},"start":{"character":2,"line":19}}},{"kind":1,"range":{"end":{"character":17,"line":20},"start":{"character":15,"line":20}}}]
-- CHECK: reply 8 {"range":{"end":{"character":14,"line":9},"start":{"character":13,"line":9}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 9 {"range":{"end":{"character":9,"line":0},"start":{"character":8,"line":0}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 10 {"range":{"end":{"character":12,"line":2},"start":{"character":11,"line":2}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 11 {"contents":{"kind":"plaintext","value":"function work.p.g : [return std.standard.integer]"},"range":{"end":{"character":12,"line":15},"start":{"character":11,"line":15}}}
-- FILE: session
initialize
open a.vhd
request 1 textDocument/references {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":8,"character":7},"context":{"includeDeclaration":false}}
request 2 textDocument/references {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":1,"character":7},"context":{"includeDeclaration":false}}
request 3 textDocument/references {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":2,"character":11},"context":{"includeDeclaration":false}}
request 4 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":6,"character":17}}
request 5 textDocument/references {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":12,"character":2},"context":{"includeDeclaration":false}}
request 6 textDocument/references {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":14,"character":4},"context":{"includeDeclaration":false}}
request 7 textDocument/documentHighlight {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":19,"character":2}}
request 8 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":21,"character":17}}
request 9 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":3,"character":12}}
request 10 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":15,"character":11}}
request 11 textDocument/hover {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":15,"character":11}}
-- FILE: a.vhd
package p is
  type r is record f : bit; end record r;
  function g return integer;
end package p;
package body p is
  function g return integer is begin return 1; end function g;
end package body p;
use work.p.all;
entity e is end entity e;
architecture a of e is
  signal s : integer;
begin
  pr : process
  begin
    lp : for i in 0 to 1 loop
      s <= g;
    end loop lp;
    wait;
  end process pr;
  gn : if true generate
  end generate gn;
end architecture a;
