-- Random reads and writes through the controller into the checking
-- SDRAM model, long enough to need several refreshes.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library sdram_lib;
use sdram_lib.sdram_pkg.all;

entity sdram_tb is
  generic (
    CLK_MHZ  : positive := 100;
    REQUESTS : positive := 200
  );
end entity sdram_tb;

architecture sim of sdram_tb is
  constant ROW_BITS   : positive  := 3;
  constant COL_BITS   : positive  := 3;
  constant CLK_FREQ   : frequency := CLK_MHZ * 1 MHz;
  constant CLK_PERIOD : time      := period(CLK_FREQ);

  signal clk        : std_ulogic := '0';
  signal rst        : std_ulogic := '1';
  signal req        : std_ulogic := '0';
  signal we         : std_ulogic := '0';
  signal bank       : bank_t := 0;
  signal row        : natural range 0 to 2 ** ROW_BITS - 1 := 0;
  signal col        : natural range 0 to 2 ** COL_BITS - 1 := 0;
  signal wdata      : data_t := (others => '0');
  signal rdata      : data_t;
  signal rd_valid   : std_ulogic;
  signal busy       : std_ulogic;
  signal pins       : pins_t;
  signal ba         : bank_t;
  signal addr       : natural;
  signal dq_ctrl    : data_t;
  signal dq_mem     : data_t;
  signal refreshes  : natural;
  signal violations : natural;
  signal commands   : natural;
  signal running    : boolean := true;
begin
  clk <= not clk after CLK_PERIOD / 2 when running else '0';

  ctrl : entity sdram_lib.sdram_ctrl
    generic map (CLK_PERIOD => CLK_PERIOD, ROW_BITS => ROW_BITS, COL_BITS => COL_BITS)
    port map (clk => clk, rst => rst, req => req, we => we, bank => bank, row => row,
              col => col, wdata => wdata, rdata => rdata, rd_valid => rd_valid,
              busy => busy, pins => pins, ba => ba, addr => addr, dq_out => dq_ctrl,
              dq_in => dq_mem, refreshes => refreshes);

  memory : entity sdram_lib.sdram_model
    generic map (ROW_BITS => ROW_BITS, COL_BITS => COL_BITS)
    port map (clk => clk, pins => pins, ba => ba, addr => addr, dq_in => dq_ctrl,
              dq_out => dq_mem, violations => violations, commands => commands);

  stimulus : process is
    type ref_t is array (0 to BANKS * 2 ** (ROW_BITS + COL_BITS) - 1) of data_t;
    variable ref     : ref_t := (others => (others => 'U'));
    variable seed    : natural := 7;
    variable index   : natural;
    variable b, r, c : natural;
    variable reads   : natural := 0;

    impure function rand(bound : positive) return natural is
    begin
      seed := (seed * 1103 + 12345) mod 2 ** 20;
      return (seed / 256) mod bound;
    end function rand;
  begin
    report "clock " & image(CLK_FREQ) & ", period " & time'image(CLK_PERIOD);
    wait for 4 * CLK_PERIOD;
    rst <= '0';
    wait until rising_edge(clk);
    for n in 1 to REQUESTS loop
      -- Mostly stay in a few rows so that both hits and conflicts occur.
      b := rand(2);
      r := rand(3);
      c := rand(2 ** COL_BITS);
      index := (b * 2 ** ROW_BITS + r) * 2 ** COL_BITS + c;
      wait until rising_edge(clk) and busy = '0' for 2 us;
      assert busy = '0' report "controller stuck busy" severity failure;
      bank <= b;
      row  <= r;
      col  <= c;
      if rand(2) = 0 or ref(index)(0) = 'U' then
        we    <= '1';
        wdata <= std_ulogic_vector(to_unsigned(n * 37, 16));
        ref(index) := std_ulogic_vector(to_unsigned(n * 37, 16));
      else
        we <= '0';
      end if;
      req <= '1';
      wait until rising_edge(clk);
      req <= '0';
      if we = '0' then
        wait on rd_valid until rd_valid = '1' for 50 * CLK_PERIOD;
        assert rd_valid = '1' report "read timed out" severity failure;
        assert rdata = ref(index)
          report "read " & to_hstring(rdata) & " expected " & to_hstring(ref(index))
          severity failure;
        reads := reads + 1;
      end if;
      wait until busy = '0' for 1 us;
    end loop;
    wait for 10 * CLK_PERIOD;
    report "commands " & integer'image(commands) & ", refreshes " & integer'image(refreshes)
      & ", reads " & integer'image(reads);
    assert violations = 0 report integer'image(violations) & " timing violations"
      severity failure;
    assert refreshes > 0 and reads > 0 severity failure;
    report "sdram_timing_model: PASS";
    running <= false;
    wait for CLK_PERIOD;
    std.env.finish;
  end process stimulus;
end architecture sim;
