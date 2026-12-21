-- Of overloaded procedures, only the one called is a child of the caller
-- (LRM 4.3): a process with a sensitivity list cannot call the overload
-- that waits (LRM 11.3), whichever of the two is declared first.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:361..366: error[DT0338]: procedure p contains a wait statement, which cannot be executed in a process with a sensitivity list (LRM 11.3)
-- CHECK-NEXT: t.vhd:371..376: error[DT0338]: procedure q contains a wait statement, which cannot be executed in a process with a sensitivity list (LRM 11.3)
-- FILE: t.vhd
entity e is
end entity e;

architecture a of e is
  signal s : bit;

  procedure p(x : integer) is
  begin
    wait for 1 ns;
  end procedure;

  procedure p(x : bit) is
  begin
  end procedure;

  procedure q(x : bit) is
  begin
  end procedure;

  procedure q(x : integer) is
  begin
    wait for 1 ns;
  end procedure;
begin
  r : process (s) is
  begin
    p(1);
    q(1);
  end process r;
end architecture a;
