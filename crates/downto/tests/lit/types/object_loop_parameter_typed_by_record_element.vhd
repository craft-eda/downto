-- The parameter of a loop or generate statement has the base type of its
-- discrete range (LRM 10.10, 11.8), also where a bound is an element of a
-- record (LRM 8.3) that is named by a simple, an indexed or a selected name or
-- designated by an access value. What reads it is checked: b takes no integer.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK:   type work.e(a).t : array (fr(0).first to fr(1).last : std.standard.integer) of std.standard.bit
-- CHECK:   generate-parameter work.e(a).g.i : std.standard.integer
-- CHECK:   loop-parameter work.e(a).process#1.loop.i : std.standard.integer
-- CHECK:   loop-parameter work.e(a).process#1.loop.i : std.standard.integer
-- CHECK:   loop-parameter work.e(a).process#1.loop.i : std.standard.integer
-- CHECK:   loop-parameter work.e(a).process#1.loop.i : work.e(a).color
-- CHECK:   loop-parameter work.e(a).process#1.loop.i : std.standard.integer
-- CHECK:   loop-parameter work.e(a).process#1.loop.i : std.standard.integer
-- CHECK: t.vhd:926..927: error[DT0302]: expression of type integer where type bit is required
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
entity e is end entity;
architecture a of e is
  type color is (red, green, blue);
  type frame is record first, last : natural; c : color; end record;
  type frames is array (0 to 1) of frame;
  type nest is record f : frame; fs : frames; end record;
  type acc is access frame;
  constant fr : frames := ((0, 3, red), (4, 7, blue));
  constant ne : nest := (fr(0), fr);
  type t is array (fr(0).first to fr(1).last) of bit;
begin
  g : for i in fr(0).last downto fr(0).first generate end generate;
  process
    variable p : acc := new frame'(fr(0));
    variable n : integer;
    variable b : bit;
  begin
    for i in fr(1).first to 7 loop n := i; end loop;
    for i in 0 to fr(n).last - 1 loop n := i; end loop;
    for i in ne.f.first to ne.fs(1).last loop n := i; end loop;
    for i in fr(0).c to blue loop null; end loop;
    for i in p.first to p.last loop n := i; end loop;
    for i in fr(1).first to 7 loop b := i; end loop;
    wait;
  end process;
end architecture;
