-- The target of a variable assignment denotes a variable (LRM 10.6.2.1):
-- not a signal, a port or an alias of a signal.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:131..140: error[DT0335]: s is a signal: the target of a variable assignment must be a variable (LRM 10.6.2.1)
-- CHECK-NEXT: t.vhd:145..154: error[DT0335]: o is a port: the target of a variable assignment must be a variable (LRM 10.6.2.1)
-- CHECK-NEXT: t.vhd:159..169: error[DT0335]: sa is a signal: the target of a variable assignment must be a variable (LRM 10.6.2.1)
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  port (o : out bit);
end;
architecture a of e is
  signal s : bit;
  alias sa : bit is s;
begin
  process
  begin
    s := '1';
    o := '0';
    sa := '1';
    wait;
  end process;
end;
