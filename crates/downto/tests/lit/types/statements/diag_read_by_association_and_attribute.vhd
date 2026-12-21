-- Association with a formal of mode in or inout reads the actual, and
-- 'EVENT, 'ACTIVE, 'LAST_EVENT and the other attributes LRM 6.5.2 lists read
-- their prefix: a signal parameter of mode out is read by neither, and a
-- linkage port is neither read nor updated by association with a parameter,
-- only with a formal of mode linkage (LRM 6.5.2).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:297..298: error[DT0345]: o is a signal parameter of mode out, which cannot be read (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:426..427: error[DT0345]: o is a signal parameter of mode out, which cannot be read (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:534..535: error[DT0345]: l is a port of mode linkage, which can be read only as the actual for a formal of mode linkage (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:548..549: error[DT0336]: l is a port of mode linkage, which can be updated only as the actual for a formal of mode linkage (LRM 6.5.2)
-- FILE: t.vhd
entity e is
  port (l : linkage bit);
end entity e;

architecture a of e is
  procedure both(signal x : inout bit) is
  begin
    x <= '0';
  end procedure;

  procedure drive(signal x : out bit) is
  begin
    x <= '1';
  end procedure;

  procedure relay(signal o : out bit) is
  begin
    both(o);
  end procedure;

  procedure watch(signal o : out bit; variable b : out boolean; variable t : out time) is
  begin
    b := o'event;
    b := o'active;
    t := o'last_event;
  end procedure;
begin
  p : process is
  begin
    both(l);
    drive(l);
    wait;
  end process p;
end architecture a;
