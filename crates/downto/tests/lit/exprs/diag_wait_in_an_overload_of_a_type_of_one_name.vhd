-- A process with a sensitivity list may not call a procedure that waits (LRM
-- 11.3). Of two overloads whose types have the same simple name, each has its
-- own body (LRM 4.2, 4.3), so only the call of the one that waits is an error.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:331..348: error[DT0338]: procedure p contains a wait statement
-- CHECK-NOT: error
-- FILE: t.vhd
package p1 is
  type t is (one, two);
end package;
package p2 is
  type t is (three, four);
end package;
entity e is
end entity;
architecture a of e is
  procedure p (x : in work.p1.t) is begin end procedure;
  procedure p (x : in work.p2.t) is begin wait for 1 ns; end procedure;
  signal s : bit;
begin
  process (s)
  begin
    p(work.p2.three);
  end process;
  process (s)
  begin
    p(work.p1.one);
  end process;
end architecture;
