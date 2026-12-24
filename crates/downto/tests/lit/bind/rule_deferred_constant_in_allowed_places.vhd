-- Names of a deferred constant that LRM 4.8 admits: the defaults of a
-- subprogram parameter and of a component generic or port in the package
-- declaration, and in the body before the full declaration, every name of
-- it after its full declaration, and names of it in other units or after a
-- nested package body. Nothing is reported, also under --strict. NVC 1.23.1
-- and GHDL 6.1.0 accept p.vhd.
-- RUN: downto bind --strict p.vhd u.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NOT: error
-- FILE: p.vhd
package p is
  constant b : integer;
  function f (x : integer := b + 1) return integer;
  procedure q (constant x : integer := b; signal y : out integer);
  component c is
    generic (g : integer := b);
    port (i : in integer := b);
  end component;
end package;
package body p is
  function g (x : integer := b) return integer is
  begin
    return x;
  end function;
  constant b : integer := 4;
  constant d : integer := b + g;
  function f (x : integer := b + 1) return integer is
  begin
    return x + b;
  end function;
  procedure q (constant x : integer := b; signal y : out integer) is
  begin
    y <= x + p.b;
  end procedure;
end package body;
-- FILE: u.vhd
use work.p.all;
package u is
  constant k : integer := b;
end package;
entity e is
end entity;
architecture a of e is
  package n is
    constant b : integer;
  end package n;
  package body n is
    constant b : integer := 1;
    constant c : integer := b;
  end package body n;
  constant z : integer := n.b;
begin
end architecture;
