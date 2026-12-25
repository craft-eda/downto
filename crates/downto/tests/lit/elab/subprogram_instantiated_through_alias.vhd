-- An alias of an uninstantiated subprogram denotes it (LRM 6.6.3), so a
-- subprogram instantiation can name it through the alias (LRM 4.4): through
-- an alias of the alias, through one that a package instance declares,
-- through one whose signature tells two subprograms apart, and through one
-- visible beside the subprogram itself. The instances are called like any
-- other.
-- RUN: downto elab --top work.top g.vhd t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT: signal a1 : bit_vector(1 to 6)
-- CHECK-NEXT: signal a2 : bit_vector(1 to 7)
-- CHECK-NEXT: signal a3 : bit_vector(1 to 11)
-- CHECK-NEXT: signal a4 : bit_vector(1 to 8)
-- CHECK-NEXT: signal a5 : bit_vector(1 to 9)
-- CHECK-NEXT: signal a6 : bit_vector(1 to 10)
-- CHECK-NOT: error
-- FILE: g.vhd
package g is
  generic (k : integer);
  function f generic (n : integer) parameter (x : integer) return integer;
  alias held is f [integer return integer];
end package;
package body g is
  function f generic (n : integer) parameter (x : integer) return integer is
  begin
    return x + n + k;
  end function;
end package body;
-- FILE: t.vhd
package u is
  function f generic (n : integer) parameter (x : integer) return integer;
  function two generic (n : integer) parameter (x : integer) return integer;
  function two generic (n : integer) parameter (x : boolean) return integer;
  alias one is f [integer return integer];
  alias again is one [integer return integer];
  alias int is two [integer return integer];
  alias bool is two [boolean return integer];
end package;
package body u is
  function f generic (n : integer) parameter (x : integer) return integer is
  begin
    return x + n;
  end function;
  function two generic (n : integer) parameter (x : integer) return integer is
  begin
    return x + n + 1;
  end function;
  function two generic (n : integer) parameter (x : boolean) return integer is
  begin
    return n + 2;
  end function;
end package body;
package i is new work.g generic map (k => 5);
package v is
  alias f is work.u.f [integer return integer];
end package;
use work.u.f;
use work.v.f;
package both is
  function f6 is new f generic map (n => 5);
end package;
entity top is
end entity;
architecture a of top is
  function f1 is new work.u.one generic map (n => 5);
  function f2 is new work.u.again generic map (n => 5);
  function f3 is new work.i.held generic map (n => 5);
  function f4 is new work.u.int generic map (5);
  function f5 is new work.u.bool generic map (7);
  signal a1 : bit_vector(1 to f1(1));
  signal a2 : bit_vector(1 to f2(2));
  signal a3 : bit_vector(1 to f3(1));
  signal a4 : bit_vector(1 to f4(2));
  signal a5 : bit_vector(1 to f5(true));
  signal a6 : bit_vector(1 to work.both.f6(5));
begin
end architecture;
