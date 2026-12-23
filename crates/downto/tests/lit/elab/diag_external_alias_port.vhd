-- An alias of an external signal used as a port actual associates the
-- signal the name denotes (LRM 6.6.2, 6.5.7.1), which must already be
-- elaborated (LRM 14.2): each association before the instance that
-- declares it is reported once, at the actual, and the one after it is not.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   external signal .top.dut.done : bit -> :top:dut:done
-- CHECK-NEXT:   monitor: work.my_monitor(a)
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:   monitor2: work.my_monitor(a)
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:   dut: work.dut(a)
-- CHECK-NEXT:     port done : out bit
-- CHECK-NEXT:   monitor3: work.my_monitor(a)
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT: t.vhd:324..332: error[DT0465]: done at :top:dut:done is not yet elaborated where alias done_sig of the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NEXT: t.vhd:386..394: error[DT0465]: done at :top:dut:done is not yet elaborated where alias done_sig of the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity my_monitor is port (d : in bit); end; architecture a of my_monitor is begin end;
entity dut is port (done : out bit); end; architecture a of dut is begin end;
entity top is end entity;
architecture rtl of top is
  alias done_sig is << signal .top.dut.done : bit >>;
begin
  monitor : entity work.my_monitor port map (done_sig);
  monitor2 : entity work.my_monitor port map (d => done_sig);
  dut : entity work.dut;
  monitor3 : entity work.my_monitor port map (done_sig);
end architecture;
