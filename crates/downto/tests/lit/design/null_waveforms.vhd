-- A sequential assignment of `null` turns the driver of a guarded signal off
-- (DS-9, LRM 10.5.2.2).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process p in block 0: process on list en, d at
-- CHECK-NEXT: if (en = '1') : type 2
-- CHECK-NEXT: pad <= d
-- CHECK-NEXT: else
-- CHECK-NEXT: pad <= null after 1000000 fs
-- FILE: t.vhd
entity top is
  port (en, d : in bit);
end entity;
architecture rtl of top is
  function wired(x : bit_vector) return bit is
  begin
    return '1';
  end function;
  signal pad : wired bit bus;
begin
  p : process (en, d)
  begin
    if en = '1' then
      pad <= d;
    else
      pad <= null after 1 ns;
    end if;
  end process;
end architecture;
