-- An item of a process has the places of the assignments to its signal that a
-- path can leave there, a `select` that of the if statement, and an assertion its
-- own. An assignment that later ones replace on every path is not among them
-- (WS-14).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process p in block 0 at t.vhd:98..99: items 0
-- CHECK-NEXT: item 0: assign x : type 0, start run, from t.vhd:162..169, t.vhd:214..221
-- CHECK-NEXT: data: select (c = '1'): (a and c), else a
-- CHECK-NEXT: left out: assertion at t.vhd:238..253
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- FILE: t.vhd
entity top is
  port (a, c : in bit; x : out bit);
end entity;
architecture rtl of top is
begin
  p : process (all)
    variable n : bit;
  begin
    x <= c;
    x <= a;
    n := a and c;
    if c = '1' then
      x <= n;
    end if;
    assert n = '0';
  end process;
end architecture;
