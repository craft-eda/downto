-- The document symbols of a file are its design units with their
-- declarations, statements and labels nested as written; workspace symbols
-- match a query against the names of every file of the project, ignoring
-- case, each with the name of its container.
-- RUN: downto serve session a.vhd b.vhd | FileCheck %s
-- CHECK: reply 1 [{"children":[{"kind":8,"name":"clk","range":{"end":{"character":20,"line":2},"start":{"character":8,"line":2}},"selectionRange":{"end":{"character":11,"line":2},"start":{"character":8,"line":2}}},{"kind":8,"name":"cnt","range":{"end":{"character":39,"line":2},"start":{"character":22,"line":2}},"selectionRange":{"end":{"character":25,"line":2},"start":{"character":22,"line":2}}}],"kind":11,"name":"counter","range":{"end":{"character":11,"line":3},"start":{"character":0,"line":1}},"selectionRange":{"end":{"character":14,"line":1},"start":{"character":7,"line":1}}},{"children":[{"kind":13,"name":"st","range":{"end":{"character":20,"line":5},"start":{"character":2,"line":5}},"selectionRange":{"end":{"character":11,"line":5},"start":{"character":9,"line":5}}},{"children":[{"kind":13,"name":"v","range":{"end":{"character":30,"line":8},"start":{"character":4,"line":8}},"selectionRange":{"end":{"character":14,"line":8},"start":{"character":13,"line":8}}}],"kind":24,"name":"tick","range":{"end":{"character":14,"line":11},"start":{"character":2,"line":7}},"selectionRange":{"end":{"character":6,"line":7},"start":{"character":2,"line":7}}}],"kind":5,"name":"rtl","range":{"end":{"character":17,"line":12},"start":{"character":0,"line":4}},"selectionRange":{"end":{"character":16,"line":4},"start":{"character":13,"line":4}}}]
-- CHECK: reply 2 [{"containerName":"p","kind":12,"location":{"range":{"end":{"character":19,"line":2},"start":{"character":11,"line":2}},"uri":"file:///work/a.vhd"},"name":"cnt_next"},{"containerName":"counter","kind":8,"location":{"range":{"end":{"character":25,"line":2},"start":{"character":22,"line":2}},"uri":"file:///work/b.vhd"},"name":"cnt"}]
-- FILE: session
initialize
request 1 textDocument/documentSymbol {"textDocument":{"uri":"file:///work/b.vhd"}}
request 2 workspace/symbol {"query":"cnt"}
-- FILE: a.vhd
package p is
  type state is (idle, busy);
  function cnt_next(x : natural) return natural;
end package;
-- FILE: b.vhd
use work.p.all;
entity counter is
  port (clk : in bit; cnt : out natural);
end entity;
architecture rtl of counter is
  signal st : state;
begin
  tick : process (clk)
    variable v : natural := 0;
  begin
    v := cnt_next(v);
  end process;
end architecture;
