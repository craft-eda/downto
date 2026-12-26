-- The wait statement with each of its clauses. Without a sensitivity clause
-- the signals are those that the condition reads; with neither there are
-- none (DS-9, LRM 10.2). The condition operator applies to a condition.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process p in block 0: process at
-- CHECK-NEXT: variable i : type 1 at
-- CHECK-NEXT: variable t : type 5 at
-- CHECK-NEXT: first: wait
-- CHECK-NEXT: wait on clk, v(1)
-- CHECK-NEXT: wait on go until go
-- CHECK-NEXT: wait on clk, v, v(3) until ((clk = '1') and (v(i) = v(3))) : type 7
-- CHECK-NEXT: wait until (i = 3) : type 7
-- CHECK-NEXT: wait on rst until go
-- CHECK-NEXT: wait on clk until (?? clk) : type 7
-- CHECK-NEXT: wait for 5000000 fs
-- CHECK-NEXT: wait for (t + 1000000 fs) : type 9
-- CHECK-NEXT: wait on clk until go for 10000000 fs
-- CHECK-NEXT: wait on rst until (rst'event and (rst'last_value = '0')) : type 7
-- FILE: t.vhd
entity top is
  port (clk, rst : in bit; v : in bit_vector(3 downto 0); n : in natural);
end entity;
architecture rtl of top is
  signal go : boolean;
  constant step : delay_length := 5 ns;
begin
  p : process
    variable i : natural;
    variable t : time;
    alias top_bit : bit is v(3);
  begin
    first : wait;
    wait on clk, v(1);
    wait until go;
    wait until clk = '1' and v(i) = top_bit;
    wait until i = 3;
    wait on rst until go;
    wait until clk;
    wait for step;
    wait for t + 1 ns;
    wait on clk until go for 2 * step;
    wait until rst'event and rst'last_value = '0';
  end process;
end architecture;
