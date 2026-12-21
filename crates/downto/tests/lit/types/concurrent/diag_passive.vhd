-- The statements of an entity are passive: no process there contains a
-- signal assignment, and neither a process nor a concurrent procedure call
-- there calls a procedure that contains one, a force included, directly
-- or through other procedures (LRM 3.2.4, 11.3, 11.4, 10.5.2.1). GHDL
-- 6.1.0 rejects all four; NVC 1.23.1 rejects the first only.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:321..330: error[DT0374]: a process in an entity statement part must be passive, so it cannot contain a signal assignment (LRM 11.3, 3.2.4)
-- CHECK-NEXT: t.vhd:378..387: error[DT0374]: procedure relay, through procedure drive, contains a signal assignment, so a process in an entity statement part, which must be passive, cannot call it (LRM 11.3, 3.2.4)
-- CHECK-NEXT: t.vhd:415..424: error[DT0374]: procedure drive contains a signal assignment, so a concurrent procedure call in an entity statement part, which must be passive, cannot call it (LRM 11.3, 3.2.4)
-- CHECK-NEXT: t.vhd:496..503: error[DT0374]: procedure pin contains a signal assignment, so a process in an entity statement part, which must be passive, cannot call it (LRM 11.3, 3.2.4)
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
  procedure pin (signal x : out bit) is
  begin
    x <= force '1';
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
  -- A force is a form of signal assignment too.
  process
  begin
    pin(o);
    wait;
  end process;
end;
architecture a of e is
begin
end;
