-- A bound of a loop may call a method of a protected object (LRM 5.6.2), so
-- the loop parameter has the type of the result, or INTEGER for a universal
-- other bound (LRM 5.3.2.2, 10.10): the loop is in the design, with a range
-- each execution evaluates. Of overloaded methods only one takes the actuals.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: type 2: std.standard.integer range -2147483648 to 2147483647
-- CHECK: type {{[0-9]+}}: mode = work.p.mode enumeration
-- CHECK: for i : type 2 in 0 to (sv.unknown {{[0-9]+}}() - 1) loop
-- CHECK: for j : type 2 in v.unknown {{[0-9]+}}() downto 1 loop
-- CHECK: for k : type 2 in v.unknown {{[0-9]+}}(2) to v.unknown {{[0-9]+}}(4) loop
-- CHECK: for m : type {{[0-9]+}} in idle to v.unknown {{[0-9]+}}(2) loop
-- CHECK: for q : type {{[0-9]+}} in idle to v.unknown {{[0-9]+}}(1) loop
-- CHECK-NOT: how often the loop runs
-- FILE: t.vhd
package p is
  type mode is (idle, busy, done);
  type counter is protected
    impure function count return natural;
    impure function count (n : natural) return natural;
    impure function last (n : natural := 1) return mode;
  end protected;
  type box is record
    n : natural;
  end record;
end package;
package body p is
  type counter is protected body
    variable c : natural := 3;
    impure function count return natural is
    begin
      return c;
    end function;
    impure function count (n : natural) return natural is
    begin
      return c + n;
    end function;
    impure function last (n : natural := 1) return mode is
    begin
      return done;
    end function;
  end protected body;
end package body;
entity top is
end entity;
architecture a of top is
  signal s : integer;
  shared variable sv : work.p.counter;
begin
  process
    variable v : work.p.counter;
    variable x : integer := 0;
  begin
    for i in 0 to sv.count - 1 loop
      x := x + i;
    end loop;
    for j in v.count downto 1 loop
      x := x + j;
    end loop;
    for k in v.count(2) to v.count(4) loop
      x := x + k;
    end loop;
    for m in work.p.idle to v.last(2) loop
      x := x + work.p.mode'pos(m);
    end loop;
    for q in work.p.idle to v.last loop
      x := x + work.p.mode'pos(q);
    end loop;
    s <= x;
    wait;
  end process;
end architecture;
