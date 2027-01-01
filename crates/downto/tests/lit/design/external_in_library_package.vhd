-- An external name in a library package is unknown, by an alias and in a
-- subprogram. One in a subprogram of a package of the design entity is the object
-- (DS-5, DS-12, LRM 8.7).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: signal s : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK: unit 1: work.top(rtl)
-- CHECK: unknown 0: the value assigned: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value assigned is an external name whose object is not known (in work.top(rtl))
-- CHECK-NEXT: unknown 1: the value returned: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value returned is not evaluated (external) (in work.top(rtl))
-- CHECK-NEXT: port c : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port x : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port y : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port z : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:u:s : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance u in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0: process on list c at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: x <= unknown 0
-- CHECK-NEXT: y <= subprogram 0() : type 0
-- CHECK-NEXT: z <= subprogram 1() : type 0
-- CHECK-NEXT: subprogram 0: impure function work.p.get[return std.standard.bit] return type 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: return value unknown 1
-- CHECK-NEXT: subprogram 1: impure function work.top(rtl).q.get[return std.standard.bit] return type 0 in block 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: return value global 0
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value returned is not evaluated (external) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value assigned is an external name whose object is not known (in work.top(rtl))
-- FILE: t.vhd
package p is
  alias pa is << signal .top.u.s : bit >>;
  impure function get return bit;
end package;
package body p is
  impure function get return bit is
  begin
    return << signal .top.u.s : bit >>;
  end function;
end package body;
entity leaf is
end entity;
architecture rtl of leaf is
  signal s : bit;
begin
end architecture;
entity top is
  port (c : in bit; x, y, z : out bit);
end entity;
architecture rtl of top is
  package q is
    impure function get return bit;
  end package;
  package body q is
    impure function get return bit is
    begin
      return << signal .top.u.s : bit >>;
    end function;
  end package body;
begin
  u : entity work.leaf;
  process (c)
  begin
    x <= work.p.pa;
    y <= work.p.get;
    z <= q.get;
  end process;
end architecture;
