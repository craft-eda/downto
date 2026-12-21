-- The statements of an entity are passive: no process there contains a
-- signal assignment, and neither a process nor a concurrent procedure call
-- there calls a procedure that contains one, directly or through other
-- procedures (LRM 3.2.4, 11.3, 11.4). GHDL 6.1.0 rejects all three; NVC
-- 1.23.1 rejects the first only.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:236..245: error[DT0374]: a process in an entity statement part must be passive, so it cannot contain a signal assignment (LRM 11.3, 3.2.4)
-- CHECK-NEXT: t.vhd:293..302: error[DT0374]: procedure relay, through procedure drive, contains a signal assignment, so a process in an entity statement part, which must be passive, cannot call it (LRM 11.3, 3.2.4)
-- CHECK-NEXT: t.vhd:330..339: error[DT0374]: procedure drive contains a signal assignment, so a concurrent procedure call in an entity statement part, which must be passive, cannot call it (LRM 11.3, 3.2.4)
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  port (i : in bit; o : out bit);
  procedure drive (signal x : out bit) is
  begin
    x <= '1';
  end procedure;
  procedure relay (signal x : out bit) is
  begin
    drive(x);
  end procedure;
begin
  process
  begin
    o <= '1';
    wait;
  end process;
  process
  begin
    relay(o);
    wait;
  end process;
  drive(o);
end;
architecture a of e is
begin
end;
