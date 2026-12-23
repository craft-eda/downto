-- Under --strict, an array or record constraint imposed on a type mark
-- whose subtype is already constrained is DT0913 where a static
-- expression is required and it is static only by that subtype. Read
-- literally, LRM 9.4.2 and 9.4.3 form a static array or record subtype
-- only by imposing a static constraint on an unconstrained type (LRM 5.1),
-- and (open) in place of an index constraint is none. So:
-- - (open) over a mark that gives the index ranges, at the outermost
--   level (d, the signal s and the external name xd of subtype d) and in
--   element constraints (f3 and f3'element, rc7, a3);
-- - a record constraint on a record subtype that has one (r3, through the
--   array type ar3 of it in x3; a3);
-- - an index or record constraint on a type whose declaration constrains
--   an element, as m4 on mem and lc2 on lc (through the array type la2 of
--   it), each of which declares a subtype of an anonymous type (LRM
--   5.3.2.1, 5.3.3), and the indication of the external name xk;
-- - a constant of such a subtype (kd) is not globally static either (LRM
--   9.4.3 e), so the condition of the if generate is reported (LRM 11.8).
-- A place that is only globally static by default stays DT0386 (dg), and
-- one that DT0903 also lowers is reported as DT0903 only.
-- RUN: not downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: variable work.e(a).process#1.n : std.standard.integer
-- CHECK-NEXT: t.vhd:1324..1338: error[DT0913]: the condition of an if generate statement is static only because a subtype whose constraint is imposed on a type mark that is already constrained counts as static, as kd is a constant that is not locally static; read literally, LRM 9.4.2 and 9.4.3 form a static array or record subtype only by imposing a static constraint on an unconstrained type (LRM 5.1, 11.8, 9.4)
-- CHECK-NEXT: t.vhd:1438..1446: error[DT0913]: this choice is locally static only because a subtype whose constraint is imposed on a type mark that is already constrained counts as static, as the subtype of d is not locally static; read literally, LRM 9.4.2 and 9.4.3 form a static array or record subtype only by imposing a static constraint on an unconstrained type (LRM 5.1, 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1467..1480: error[DT0913]: this choice is locally static only because a subtype whose constraint is imposed on a type mark that is already constrained counts as static, as the subtype of s is not locally static; read literally, LRM 9.4.2 and 9.4.3 form a static array or record subtype only by imposing a static constraint on an unconstrained type (LRM 5.1, 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1501..1515: error[DT0913]: this choice is locally static only because a subtype whose constraint is imposed on a type mark that is already constrained counts as static, as the subtype of xd is not locally static; read literally, LRM 9.4.2 and 9.4.3 form a static array or record subtype only by imposing a static constraint on an unconstrained type (LRM 5.1, 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1536..1550: error[DT0913]: this choice is locally static only because a subtype whose constraint is imposed on a type mark that is already constrained counts as static, as the subtype of f3 is not locally static; read literally, LRM 9.4.2 and 9.4.3 form a static array or record subtype only by imposing a static constraint on an unconstrained type (LRM 5.1, 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1571..1593: error[DT0913]: this choice is locally static only because a subtype whose constraint is imposed on a type mark that is already constrained counts as static, as the subtype f3'element denotes is not locally static; read literally, LRM 9.4.2 and 9.4.3 form a static array or record subtype only by imposing a static constraint on an unconstrained type (LRM 5.1, 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1614..1629: error[DT0913]: this choice is locally static only because a subtype whose constraint is imposed on a type mark that is already constrained counts as static, as the subtype of rc7 is not locally static; read literally, LRM 9.4.2 and 9.4.3 form a static array or record subtype only by imposing a static constraint on an unconstrained type (LRM 5.1, 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1650..1664: error[DT0913]: this choice is locally static only because a subtype whose constraint is imposed on a type mark that is already constrained counts as static, as the subtype of a3 is not locally static; read literally, LRM 9.4.2 and 9.4.3 form a static array or record subtype only by imposing a static constraint on an unconstrained type (LRM 5.1, 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1685..1699: error[DT0913]: this choice is locally static only because a subtype whose constraint is imposed on a type mark that is already constrained counts as static, as the subtype of x3 is not locally static; read literally, LRM 9.4.2 and 9.4.3 form a static array or record subtype only by imposing a static constraint on an unconstrained type (LRM 5.1, 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1720..1734: error[DT0913]: this choice is locally static only because a subtype whose constraint is imposed on a type mark that is already constrained counts as static, as the subtype of m4 is not locally static; read literally, LRM 9.4.2 and 9.4.3 form a static array or record subtype only by imposing a static constraint on an unconstrained type (LRM 5.1, 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1755..1769: error[DT0913]: this choice is locally static only because a subtype whose constraint is imposed on a type mark that is already constrained counts as static, as the subtype of xk is not locally static; read literally, LRM 9.4.2 and 9.4.3 form a static array or record subtype only by imposing a static constraint on an unconstrained type (LRM 5.1, 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1790..1805: error[DT0386]: this choice is only globally static, as the subtype of dg is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1826..1881: error[DT0903]: this choice is locally static only because a qualified expression or a conversion with a type mark that is not fully constrained counts as static by its operand, as bit_vector is not a static subtype; read literally, LRM 9.4.2 i, j and 9.4.3 n, o make it not static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1902..1918: error[DT0913]: this choice is locally static only because a subtype whose constraint is imposed on a type mark that is already constrained counts as static, as the subtype of la2 is not locally static; read literally, LRM 9.4.2 and 9.4.3 form a static array or record subtype only by imposing a static constraint on an unconstrained type (LRM 5.1, 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  generic (g : natural := 3);
end;
architecture a of e is
  type u2 is array (natural range <>) of bit_vector;
  type u3 is array (natural range <>) of u2;
  type rr is record f : bit_vector; h : u2; end record;
  type ar is array (natural range <>) of rr;
  type mem is array (natural range <>) of bit_vector(7 downto 0);
  subtype c is u2(0 to 1);
  subtype d is c(open)(3 downto 0);
  subtype cg is u2(0 to g);
  subtype dg is cg(open)(3 downto 0);
  subtype d3 is u3(0 to 0)(0 to 1);
  subtype f3 is d3(open)(open)(3 downto 0);
  subtype ra is ar(0 to 1);
  subtype rc7 is ra(open)(f(3 downto 0), h(0 to 1)(7 downto 0));
  subtype r1 is rr(f(3 downto 0));
  subtype r3 is r1(h(0 to 1)(7 downto 0));
  subtype a1 is ar(0 to 1)(f(3 downto 0));
  subtype a3 is a1(open)(h(0 to 1)(7 downto 0));
  type ar3 is array (natural range <>) of r3;
  subtype x3 is ar3(0 to 2);
  subtype m4 is mem(0 to 3);
  type lc is record t : bit_vector(0 to 3); u : bit_vector; end record;
  subtype lc2 is lc(u(0 to 1));
  type la2 is array (0 to 1) of lc2;
  signal s : d;
  constant kd : d := (others => "0000");
  constant kk : rc7 := (others => (f => "0000", h => (0 => x"00", 1 => x"01")));
  alias xd is <<signal .e.s : d>>;
  alias xk is <<constant .e.kk : ra(open)(f(3 downto 0), h(0 to 1)(7 downto 0))>>;
begin
  g1 : if kd(0) = "0000" generate
  end generate;
  process
    variable n : integer := 0;
  begin
    case n is
      when d'length => null;
      when s'length + 10 => null;
      when xd'length + 20 => null;
      when f3'length + 30 => null;
      when f3'element'length + 40 => null;
      when rc7'length + 50 => null;
      when a3'length + 60 => null;
      when x3'length + 70 => null;
      when m4'length + 80 => null;
      when xk'length + 90 => null;
      when dg'length + 100 => null;
      when m4'length + boolean'pos(bit_vector'("01") = "01") + 110 => null;
      when la2'length + 120 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
