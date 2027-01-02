-- A wait statement without a sensitivity clause waits for the signals in the
-- index expressions of a prefix too, and one with a clause for its names alone.
-- The signals that a called function reads follow the same rule (LRM 10.2, 11.3,
-- decision 0073).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: process in block 0: process at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: wait on mem; also i; until (mem(i).d = '1') : type 5
-- CHECK: process in block 0: process at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: wait on mem until (mem(i).d = '1') : type 5
-- CHECK: process in block 0: process on mem; also k at t.vhd:{{[0-9.]+}}
-- FILE: t.vhd
entity top is
  port (i, k : in integer range 0 to 3; q, r, t : out bit);
end entity;
architecture rtl of top is
  type rec is record d, e : bit; end record;
  type recs is array (0 to 3) of rec;
  signal mem : recs;
  begin
  process begin wait until mem(i).d = '1'; q <= mem(i).e; end process;
  -- A sensitivity clause is as it is written.
  process begin wait on mem until mem(i).d = '1'; r <= mem(i).e; end process;
  process (all)
    impure function read return bit is begin return mem(k).e; end function;
  begin
    t <= read;
  end process;
end architecture;
