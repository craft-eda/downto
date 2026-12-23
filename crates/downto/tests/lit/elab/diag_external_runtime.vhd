-- An external name in a process statement or a subprogram body is
-- evaluated when the statement holding it runs, during simulation (LRM
-- 8.7, 14.2). One that names no object, or an object of another class or
-- type, is reported as a warning there: the design elaborates, and the
-- name fails only if that statement runs. The same names in declarations
-- elaborated with the block are errors (diag_external_object.vhd). Names
-- that bind are not reported.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   external constant .top.u.missing : integer -> ?
-- CHECK-NEXT:   external constant .top.u.c : integer -> :top:u:c
-- CHECK-NEXT:   external signal .top.u.nothere : bit -> ?
-- CHECK-NEXT:   external constant .top.u.s : integer -> ?
-- CHECK-NEXT:   external constant .top.v.c : integer -> ?
-- CHECK-NEXT:   external constant .top.u.c : integer -> :top:u:c
-- CHECK-NEXT:   external signal .top.u.s : bit -> :top:u:s
-- CHECK-NEXT:   u: work.leaf(a)
-- CHECK-NEXT:     signal s : bit
-- CHECK-NEXT:     constant c : integer = 7
-- CHECK-NEXT:   _p0: process
-- CHECK-NEXT: t.vhd:230..269: warning[DT0467]: :top:u declares no object missing (LRM 8.7); the name is evaluated only during simulation (in instance :top)
-- CHECK-NEXT: t.vhd:499..532: warning[DT0467]: :top:u declares no object nothere (LRM 8.7); the name is evaluated only during simulation (in instance :top)
-- CHECK-NEXT: t.vhd:562..595: warning[DT0467]: the external name is of class constant, but s at :top:u:s is a signal (LRM 8.7); the name is evaluated only during simulation (in instance :top)
-- CHECK-NEXT: t.vhd:625..658: warning[DT0467]: v at :top is no block, generate statement, instance or package; the pathname .top.v.c names no region (LRM 8.7); the name is evaluated only during simulation (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
end entity;
architecture a of leaf is
  signal s : bit;
  constant c : integer := 7;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  function peek return integer is
  begin
    return << constant .top.u.missing : integer >>;
  end function;
  function fine return integer is
  begin
    return << constant .top.u.c : integer >>;
  end function;
begin
  u : entity work.leaf;
  process
  begin
    wait for 1 ns;
    if false then
      report bit'image(<< signal .top.u.nothere : bit >>);
      report integer'image(<< constant .top.u.s : integer >>);
      report integer'image(<< constant .top.v.c : integer >>);
    end if;
    report integer'image(<< constant .top.u.c : integer >>);
    report bit'image(<< signal .top.u.s : bit >>);
    wait;
  end process;
end architecture;
