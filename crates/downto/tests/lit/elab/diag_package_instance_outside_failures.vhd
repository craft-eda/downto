-- A declaration that a package instance reads outside its package, or a
-- subprogram of one, is reported once, where it is elaborated; what fails in
-- the instance is reported at the instantiation. The body of a generic
-- package is elaborated with each instance of it (LRM 4.9, 14.4.2.9), so that
-- of unused, which would fail, is not elaborated.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic n : natural = 3
-- CHECK-NEXT:   constant bad : ?
-- CHECK-NEXT:   constant late : ?
-- CHECK-NEXT:   constant m : ?
-- CHECK-NEXT:   constant bad2 : ?
-- CHECK-NEXT:   constant c : natural = 6
-- CHECK-NEXT:   b: block
-- CHECK-NEXT: t.vhd:109..114: error[DT0400]: value -1 is outside the range 0 to 2147483647 of natural
-- CHECK-NEXT: t.vhd:146..151: error[DT0400]: value 0 is outside the range 1 to 2147483647 of positive (in instance :top)
-- CHECK-NEXT: t.vhd:268..275: error[DT0402]: division by zero, in the call of boom
-- CHECK-NEXT: t.vhd:219..224: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:306..311: error[DT0400]: value -2 is outside the range 0 to 2147483647 of natural
-- CHECK-NEXT: t.vhd:793..794: error[DT0400]: value -3 is outside the range 1 to 2147483647 of positive (in instance :top)
-- CHECK-NEXT: t.vhd:747..752: note: evaluation stopped here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
  generic (n : natural := 3);
end entity;
architecture a of top is
  constant bad : natural := 0 - 1;
  constant late : positive := n - 3;
  function boom(x : natural) return natural is
  begin
    return 7 / x;
  end function;
  constant m : natural := boom(0);
  constant bad2 : natural := 0 - 2;
  package g is
    generic (w : natural);
    constant k : natural := w * 2;
    constant b : natural := bad + w;
    constant l : natural := late + w;
    constant o : natural := m + w;
  end package;
  package body g is
    function sel(x : natural) return natural is
    begin
      if x > 2 then
        return bad2;
      end if;
      return 0;
    end function;
    constant s : natural := sel(w);
    constant y : positive := w - 6;
  end package body;
  package q is new g generic map (w => n);
  package unused is
    generic (v : natural);
    constant d : positive;
  end package;
  package body unused is
    constant d : positive := n - 3;
  end package body;
  constant c : natural := q.k;
begin
  b : block is
    package unused is
      generic (v : natural);
      constant d : positive;
    end package;
    package body unused is
      constant d : positive := n - 3;
    end package body;
  begin
  end block;
end architecture;
