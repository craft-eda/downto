-- A loop parameter has the base type of the discrete range of the loop (LRM
-- 5.3.2.2, 10.10), also where a bound calls a method, selected from an object
-- of the protected type (LRM 5.6.2, 8.3), or a function, and where the call
-- leaves a parameter to its default (LRM 9.3.4).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: loop-parameter work.top(a).process#1.loop.i : std.standard.integer
-- CHECK: loop-parameter work.top(a).process#1.loop.j : std.standard.integer
-- CHECK: loop-parameter work.top(a).process#1.loop.k : std.standard.integer
-- CHECK: loop-parameter work.top(a).process#1.loop.m : work.p.mode
-- CHECK: loop-parameter work.top(a).process#1.loop.n : work.p.mode
-- CHECK: loop-parameter work.top(a).process#1.loop.o : work.p.mode
-- CHECK: loop-parameter work.top(a).process#1.loop.q : work.p.mode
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
  function next_of (a : work.p.mode := work.p.idle; b : work.p.mode := work.p.done)
    return work.p.mode is
  begin
    return b;
  end function;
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
    for n in work.p.idle to v.last loop
      x := x + 1;
    end loop;
    for o in work.p.idle to next_of loop
      x := x + 1;
    end loop;
    for q in work.p.idle to next_of(b => work.p.busy) loop
      x := x + 1;
    end loop;
    s <= x;
    wait;
  end process;
end architecture;
