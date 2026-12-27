-- The types and subtypes of a package instance in a subprogram are distinct in
-- two instances of the package around, also where they look alike (LRM 4.9, 6.2).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: rec = work.pa(body).f[std.standard.integer return std.standard.integer].l.rec record (a : type 0)
-- CHECK-NEXT: type 2: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 3: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 4: sv = std.standard.bit_vector array (type 2 range 0 to 3) of type 3
-- CHECK-NEXT: type 5: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 6: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 7: rec = work.pb(body).f[std.standard.integer return std.standard.integer].l.rec record (a : type 0)
-- CHECK-NEXT: type 8: sv = std.standard.bit_vector array (type 2 range 0 to 3) of type 3
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port o : out type 0, unresolved at
-- CHECK-NEXT: port p : out type 0, unresolved at
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: o <= subprogram 0(i) : type 0
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: p <= subprogram 1(i) : type 0
-- CHECK-NEXT: subprogram 0: function work.pa.f[std.standard.integer return std.standard.integer] return type 0 at
-- CHECK-NEXT: parameter i : constant in type 0 at
-- CHECK-NEXT: constant d of work.pa(body).f[std.standard.integer return std.standard.integer].l : type 0 = 3 at
-- CHECK-NEXT: variable v : type 1 at
-- CHECK-NEXT: variable u : type 4 at
-- CHECK-NEXT: v.a := i
-- CHECK-NEXT: u(0) := '1'
-- CHECK-NEXT: return value (v.a + 3) : type 6
-- CHECK-NEXT: subprogram 1: function work.pb.f[std.standard.integer return std.standard.integer] return type 0 at
-- CHECK-NEXT: parameter i : constant in type 0 at
-- CHECK-NEXT: constant d of work.pb(body).f[std.standard.integer return std.standard.integer].l : type 0 = 5 at
-- CHECK-NEXT: variable v : type 7 at
-- CHECK-NEXT: variable u : type 8 at
-- CHECK-NEXT: v.a := i
-- CHECK-NEXT: u(0) := '1'
-- CHECK-NEXT: return value (v.a + 5) : type 6
-- CHECK-NOT: DT0600

-- FILE: t.vhd
package lp is
  generic (d : integer);
  type rec is record a : integer; end record;
  subtype sv is bit_vector(0 to 3);
end package;
package gp is
  generic (w : integer);
  function f(i : integer) return integer;
end package;
package body gp is
  function f(i : integer) return integer is
    package l is new work.lp generic map (d => w);
    variable v : l.rec;
    variable u : l.sv;
  begin
    v.a := i;
    u(0) := '1';
    return v.a + w;
  end;
end package body;
package pa is new work.gp generic map (w => 3);
package pb is new work.gp generic map (w => 5);
entity top is port (i : in integer; o, p : out integer); end entity;
architecture rtl of top is
begin
  o <= work.pa.f(i);
  p <= work.pb.f(i);
end architecture;
