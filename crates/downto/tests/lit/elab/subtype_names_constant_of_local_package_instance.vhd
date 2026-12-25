-- A subtype indication names a constant of a package instance declared in the
-- same declarative part (LRM 4.9, 5.3.2, 14.4.2.9), in an architecture, a
-- block, a process and a subprogram. The other declarations of the part keep
-- their types, so tw conforms to the generic subprogram f (LRM 4.10, 6.5.7.2).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   constant m : natural = 2
-- CHECK-NEXT:   signal s : bit_vector(0 to 5)
-- CHECK-NEXT:   signal t : bit_vector(0 to 2)
-- CHECK-NEXT:   constant z : natural = 6
-- CHECK-NEXT:   constant l : natural = 8
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     signal u : bit_vector(0 to 3)
-- CHECK-NEXT:     constant c : natural = 4
-- CHECK-NEXT:   p: process
-- CHECK-NEXT:     variable w : bit_vector(1 to 10)
-- CHECK-NEXT:     constant c : natural = 10
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (function f(x : natural) return natural);
  constant k : natural := f(3);
end package;
entity top is end entity;
architecture a of top is
  package lg is
    generic (x : natural);
    constant y : natural := x + 1;
  end package;
  package li is new lg generic map (x => 4);
  constant m : natural := 2;
  signal s : bit_vector(0 to li.y);
  signal t : bit_vector(0 to m);
  function tw(x : natural) return natural is begin return 2 * x; end function;
  package q is new work.g generic map (f => tw);
  constant z : natural := q.k;
  function len return natural is
    package fi is new lg generic map (x => 6);
    variable v : bit_vector(0 to fi.y);
  begin
    return v'length;
  end function;
  constant l : natural := len;
begin
  b : block
    package bi is new lg generic map (x => m);
    signal u : bit_vector(0 to bi.y);
    constant c : natural := u'length;
  begin
  end block;
  p : process
    package pi is new lg generic map (x => 9);
    variable w : bit_vector(1 to pi.y);
    constant c : natural := w'length;
  begin
    wait;
  end process;
end architecture;
