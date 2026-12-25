-- A function declared in a design entity can read what differs between two
-- elaborations of the block that declares it, so units whose generic it is
-- are shared within that block only: `own`, `again` and `outer` within one
-- instance of mid, `inner` not between the blocks of a generate statement. m2
-- and m3 agree and share all. One of a library package is the same everywhere
-- (DS-2, DS-10, LRM 6.5.4, 14.2).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.leaf(a)
-- CHECK: generic f : subprogram is work.mid(a).f[return std.standard.integer] at
-- CHECK: unit 1: work.leaf(a)
-- CHECK: generic f : subprogram is work.pack.f[return std.standard.integer] at
-- CHECK: unit 2: work.leaf(a)
-- CHECK: generic f : subprogram is work.mid(a).g.h[return std.standard.integer] at
-- CHECK: unit 3: work.leaf(a)
-- CHECK: generic f : subprogram is work.mid(a).g.h[return std.standard.integer] at
-- CHECK: unit 4: work.mid(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: generic n : type 0 = 1 at
-- CHECK-NEXT: block 1 g in 0: for generate, i : type 1 = 0 at
-- CHECK-NEXT: block 2 g in 0: for generate, i : type 1 = 1 at
-- CHECK-NEXT: instance own in block 0: unit 0 at
-- CHECK-NEXT: instance again in block 0: unit 0 at
-- CHECK-NEXT: instance library_one in block 0: unit 1 at
-- CHECK-NEXT: instance outer in block 1: unit 0 at
-- CHECK-NEXT: instance inner in block 1: unit 2 at
-- CHECK-NEXT: instance outer in block 2: unit 0 at
-- CHECK-NEXT: instance inner in block 2: unit 3 at
-- CHECK: unit 5: work.leaf(a)
-- CHECK: generic f : subprogram is work.mid(a).f[return std.standard.integer] at
-- CHECK: unit 6: work.leaf(a)
-- CHECK: generic f : subprogram is work.mid(a).g.h[return std.standard.integer] at
-- CHECK: unit 7: work.leaf(a)
-- CHECK: generic f : subprogram is work.mid(a).g.h[return std.standard.integer] at
-- CHECK: unit 8: work.mid(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: generic n : type 0 = 2 at
-- CHECK-NEXT: block 1 g in 0: for generate, i : type 1 = 0 at
-- CHECK-NEXT: block 2 g in 0: for generate, i : type 1 = 1 at
-- CHECK-NEXT: instance own in block 0: unit 5 at
-- CHECK-NEXT: instance again in block 0: unit 5 at
-- CHECK-NEXT: instance library_one in block 0: unit 1 at
-- CHECK-NEXT: instance outer in block 1: unit 5 at
-- CHECK-NEXT: instance inner in block 1: unit 6 at
-- CHECK-NEXT: instance outer in block 2: unit 5 at
-- CHECK-NEXT: instance inner in block 2: unit 7 at
-- CHECK: unit 9: work.top(a)
-- CHECK: instance m1 in block 0: unit 4 at
-- CHECK-NEXT: instance m2 in block 0: unit 8 at
-- CHECK-NEXT: instance m3 in block 0: unit 8 at
-- FILE: t.vhd
entity leaf is
  generic (function f return integer);
end entity;
architecture a of leaf is
begin
end architecture;
package pack is
  function f return integer;
end package;
package body pack is
  function f return integer is
  begin
    return 0;
  end function;
end package body;
entity mid is
  generic (n : integer);
end entity;
architecture a of mid is
  function f return integer is
  begin
    return n;
  end function;
begin
  own : entity work.leaf generic map (f => f);
  again : entity work.leaf generic map (f => f);
  library_one : entity work.leaf generic map (f => work.pack.f);
  g : for i in 0 to 1 generate
    function h return integer is
    begin
      return i;
    end function;
  begin
    outer : entity work.leaf generic map (f => f);
    inner : entity work.leaf generic map (f => h);
  end generate;
end architecture;
entity top is
end entity;
architecture a of top is
begin
  m1 : entity work.mid generic map (n => 1);
  m2 : entity work.mid generic map (n => 2);
  m3 : entity work.mid generic map (n => 2);
end architecture;
