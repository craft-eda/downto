-- A call and the resolution of a signal use the body of the subprogram they
-- name (LRM 4.3, 6.3), also where the types of another overload have the same
-- simple names (LRM 4.2, 4.5.1).
-- RUN: downto design --top work.e t.vhd | FileCheck %s
-- CHECK: resolved by work.e(a).r[work.p2.tv return work.p2.t]
-- CHECK: procedure work.e(a).p[work.p2.t, std.standard.bit]
-- CHECK: o <= '1'
-- CHECK: procedure work.e(a).p[work.p1.t, std.standard.bit]
-- CHECK: o <= '0'
-- CHECK-NOT: error
-- FILE: t.vhd
package p1 is
  type t is (one, two);
  type tv is array (natural range <>) of t;
end package;
package p2 is
  type t is (three, four);
  type tv is array (natural range <>) of t;
end package;
entity e is
end entity;
architecture a of e is
  function r (x : work.p1.tv) return work.p1.t;
  function r (x : work.p1.tv) return work.p1.t is begin return work.p1.two; end function;
  function r (x : work.p2.tv) return work.p2.t is begin return work.p2.four; end function;
  signal s : r work.p2.t;
  procedure p (x : in work.p1.t; signal o : out bit) is begin o <= '0'; end procedure;
  procedure p (x : in work.p2.t; signal o : out bit) is begin o <= '1'; end procedure;
  signal o1, o2 : bit;
begin
  process
  begin
    p(work.p2.three, o2);
    wait;
  end process;
  process
  begin
    p(work.p1.one, o1);
    wait;
  end process;
end architecture;
