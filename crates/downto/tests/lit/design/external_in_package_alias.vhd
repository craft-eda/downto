-- An external name in an alias that the declaration of a package of the design
-- entity has is unknown. One in an alias of the architecture is the object (DS-5,
-- DS-12, LRM 8.7).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 1: work.top(rtl)
-- CHECK: unknown 0: the value assigned: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value assigned is an external name whose object is not known (in work.top(rtl))
-- CHECK-NEXT: port c : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port x : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port y : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK: global 0 :top:u:s : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK: x <= unknown 0
-- CHECK-NEXT: y <= global 0
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value assigned is an external name whose object is not known (in work.top(rtl))
-- FILE: t.vhd
entity leaf is
end entity;
architecture rtl of leaf is
  signal s : bit;
begin
end architecture;
entity top is
  port (c : in bit; x, y : out bit);
end entity;
architecture rtl of top is
  package lp is
    alias la is << signal .top.u.s : bit >>;
  end package;
  alias aa is << signal .top.u.s : bit >>;
begin
  u : entity work.leaf;
  process (c)
  begin
    x <= lp.la;
    y <= aa;
  end process;
end architecture;
