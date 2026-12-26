-- A wait statement with a condition and a timeout, and no sensitivity clause,
-- waits on the signals of the condition (DS-9, LRM 10.2).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process p in block 0: process at
-- CHECK-NEXT: wait on c, d until (c and d) : type 2 for 5000000 fs
-- CHECK-NEXT: wait on c until c for t
-- CHECK-NEXT: wait on d until c for 1000000 fs
-- CHECK-NEXT: wait for t
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  signal c, d : boolean;
  signal t : time;
begin
  p : process
  begin
    wait until c and d for 5 ns;
    wait until c for t;
    wait on d until c for 1 ns;
    wait for t;
  end process;
end architecture;
