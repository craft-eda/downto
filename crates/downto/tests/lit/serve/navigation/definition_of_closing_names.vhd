-- A closing name repeats the designator or label of the construct it ends
-- and denotes what that defining name denotes, for every construct with a
-- closing name: design units, subprograms and operator symbols, record,
-- protected and physical types and protected bodies, components, blocks,
-- processes, statements and generate statements and their alternatives.
-- A closing name that spells another name is an error (DT0102) and answers
-- null, even where the name it spells is visible: `end function f` in mm
-- and `end architecture mis`. An element named like its record type and a
-- method named like its protected type leave the closing name to the
-- type. The label of a generate alternative is a defining name, used in a
-- configuration.
-- RUN: downto serve session a.vhd | FileCheck %s
-- CHECK: reply 1 {"range":{"end":{"character":10,"line":0},"start":{"character":8,"line":0}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 2 {"range":{"end":{"character":12,"line":1},"start":{"character":11,"line":1}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 3 {"range":{"end":{"character":10,"line":0},"start":{"character":8,"line":0}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 4 {"range":{"end":{"character":10,"line":7},"start":{"character":8,"line":7}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 5 null
-- CHECK: reply 6 {"range":{"end":{"character":10,"line":7},"start":{"character":8,"line":7}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 7 {"range":{"end":{"character":10,"line":13},"start":{"character":7,"line":13}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 8 null
-- CHECK: reply 9 {"range":{"end":{"character":8,"line":18},"start":{"character":7,"line":18}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 10 {"range":{"end":{"character":9,"line":21},"start":{"character":7,"line":21}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 11 {"range":{"end":{"character":11,"line":24},"start":{"character":7,"line":24}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 12 {"range":{"end":{"character":13,"line":25},"start":{"character":12,"line":25}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 13 {"range":{"end":{"character":9,"line":17},"start":{"character":8,"line":17}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 14 {"range":{"end":{"character":16,"line":22},"start":{"character":14,"line":22}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 15 {"range":{"end":{"character":9,"line":21},"start":{"character":7,"line":21}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 16 {"range":{"end":{"character":14,"line":26},"start":{"character":11,"line":26}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 17 {"range":{"end":{"character":9,"line":17},"start":{"character":8,"line":17}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 18 {"range":{"end":{"character":10,"line":34},"start":{"character":8,"line":34}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 19 {"range":{"end":{"character":13,"line":36},"start":{"character":12,"line":36}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 20 {"range":{"end":{"character":3,"line":38},"start":{"character":2,"line":38}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 21 {"range":{"end":{"character":6,"line":40},"start":{"character":4,"line":40}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 22 {"range":{"end":{"character":6,"line":41},"start":{"character":4,"line":41}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 23 {"range":{"end":{"character":6,"line":42},"start":{"character":4,"line":42}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 24 {"range":{"end":{"character":4,"line":39},"start":{"character":2,"line":39}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 25 {"range":{"end":{"character":13,"line":46},"start":{"character":9,"line":46}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 26 {"range":{"end":{"character":4,"line":45},"start":{"character":2,"line":45}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 27 {"range":{"end":{"character":12,"line":49},"start":{"character":10,"line":49}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 28 {"range":{"end":{"character":69,"line":49},"start":{"character":67,"line":49}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 29 {"range":{"end":{"character":4,"line":49},"start":{"character":2,"line":49}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 30 {"range":{"end":{"character":4,"line":50},"start":{"character":2,"line":50}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 31 {"range":{"end":{"character":14,"line":35},"start":{"character":13,"line":35}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 32 {"range":{"end":{"character":16,"line":52},"start":{"character":14,"line":52}},"uri":"file:///work/a.vhd"}
-- CHECK: reply 40 [{"range":{"end":{"character":13,"line":46},"start":{"character":9,"line":46}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":34,"line":46},"start":{"character":30,"line":46}},"uri":"file:///work/a.vhd"}]
-- CHECK: reply 41 [{"range":{"end":{"character":12,"line":49},"start":{"character":10,"line":49}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":34,"line":49},"start":{"character":32,"line":49}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":42,"line":52},"start":{"character":40,"line":52}},"uri":"file:///work/a.vhd"}]
-- CHECK: reply 42 [{"range":{"end":{"character":14,"line":20},"start":{"character":13,"line":20}},"uri":"file:///work/a.vhd"}]
-- CHECK: reply 43 [{"range":{"end":{"character":18,"line":23},"start":{"character":16,"line":23}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":9,"line":29},"start":{"character":7,"line":29}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":23,"line":31},"start":{"character":21,"line":31}},"uri":"file:///work/a.vhd"}]
-- CHECK: reply 44 [{"range":{"end":{"character":12,"line":4},"start":{"character":11,"line":4}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":61,"line":4},"start":{"character":60,"line":4}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":45,"line":11},"start":{"character":44,"line":11}},"uri":"file:///work/a.vhd"}]
-- CHECK: reply 45 [{"range":{"end":{"character":28,"line":13},"start":{"character":25,"line":13}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":22,"line":14},"start":{"character":19,"line":14}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":21,"line":35},"start":{"character":18,"line":35}},"uri":"file:///work/a.vhd"},{"range":{"end":{"character":23,"line":52},"start":{"character":20,"line":52}},"uri":"file:///work/a.vhd"}]
-- CHECK: reply 46 {"contents":{"kind":"plaintext","value":"alternative work.mis(a).gi.a2"},"range":{"end":{"character":69,"line":49},"start":{"character":67,"line":49}}}
-- FILE: session
initialize
open a.vhd
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":2,"character":12}}
request 2 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":4,"character":60}}
request 3 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":5,"character":17}}
request 4 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":9,"character":12}}
request 5 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":11,"character":60}}
request 6 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":12,"character":17}}
request 7 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":13,"character":25}}
request 8 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":16,"character":17}}
request 9 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":20,"character":13}}
request 10 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":23,"character":16}}
request 11 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":24,"character":62}}
request 12 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":25,"character":31}}
request 13 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":27,"character":12}}
request 14 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":30,"character":40}}
request 15 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":31,"character":21}}
request 16 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":32,"character":70}}
request 17 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":33,"character":17}}
request 18 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":34,"character":40}}
request 19 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":36,"character":27}}
request 20 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":38,"character":28}}
request 21 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":40,"character":29}}
request 22 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":41,"character":43}}
request 23 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":42,"character":39}}
request 24 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":44,"character":14}}
request 25 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":46,"character":30}}
request 26 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":48,"character":15}}
request 27 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":49,"character":32}}
request 28 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":49,"character":84}}
request 29 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":49,"character":101}}
request 30 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":50,"character":45}}
request 31 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":51,"character":17}}
request 32 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":52,"character":80}}
request 40 textDocument/references {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":46,"character":9},"context":{"includeDeclaration":true}}
request 41 textDocument/references {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":49,"character":10},"context":{"includeDeclaration":true}}
request 42 textDocument/references {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":18,"character":7},"context":{"includeDeclaration":false}}
request 43 textDocument/references {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":21,"character":7},"context":{"includeDeclaration":false}}
request 44 textDocument/references {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":1,"character":11},"context":{"includeDeclaration":false}}
request 45 textDocument/references {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":13,"character":7},"context":{"includeDeclaration":false}}
request 46 textDocument/hover {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":49,"character":67}}
-- FILE: a.vhd
package pk is
  function f return integer;
end package pk;
package body pk is
  function f return integer is begin return 1; end function f;
end package body pk;
use work.pk.all;
package mm is
  function g return integer;
end package mm;
package body mm is
  function g return integer is begin return f; end function f;
end package body mm;
entity mis is end entity mis;
architecture a2 of mis is
begin
end architecture mis;
package q is
  type r is record
    r : integer;
  end record r;
  type pt is protected
    procedure pt;
  end protected pt;
  type dist is range 0 to 10 units mm; m = 1000 mm; end units dist;
  component c is end component c;
  function "+"(a, b : bit) return bit;
end package q;
package body q is
  type pt is protected body
    procedure pt is begin end procedure pt;
  end protected body pt;
  function "+"(a, b : bit) return bit is begin return a; end function "+";
end package body q;
context cx is library ieee; end context cx;
architecture a of mis is
  procedure p is begin end p;
begin
  b : block begin end block b;
  pr : process begin
    l1 : if true then end if l1;
    l2 : case 1 is when others => end case l2;
    lp : for i in 0 to 1 loop end loop lp;
    wait;
  end process pr;
  gc : case 1 generate
    when alt1: 1 => begin end alt1;
    when others => end;
  end generate gc;
  gi : if a1: true generate end a1; elsif false generate end; else a2: generate end a2; end generate gi;
  gf : for i in 0 to 1 generate end generate gf;
end architecture a;
configuration cf of mis is for a for gi(a1) end for; end for; end configuration cf;
