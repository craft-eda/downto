library ieee;
use ieee.numeric_bit.all;
use work.default_format;
use work.default_format."=";
use std.env.finish;

entity framer_tb is
  generic (BYTES : positive := 4);
end entity framer_tb;

architecture sim of framer_tb is
  function ramp(n : positive) return bit_vector is
    variable r : bit_vector(8 * n - 1 downto 0);
  begin
    for i in 0 to n - 1 loop
      r(8 * i + 7 downto 8 * i) := bit_vector(to_unsigned(16#A0# + i, 8));
    end loop;
    return r;
  end function;

  signal clk     : bit := '0';
  signal send    : bit := '0';
  signal busy    : bit;
  signal txd     : bit_vector(7 downto 0);
  signal field   : default_format.field_t;
  signal locked  : boolean;
  signal rx_len  : work.short_format.length_t;
  signal locked2 : boolean;
  signal len2    : default_format.length_t;
  signal running : boolean := true;
begin
  clk <= not clk after 5 ns when running;

  tx : entity work.framer
    generic map (fmt => default_format, GAP => 1)
    port map (clk, send, BYTES, ramp(BYTES), busy, txd, field);

  rx_std : entity work.deframer
    generic map (fmt => default_format)
    port map (clk, txd, locked2, len2);

  rx_short : entity work.deframer
    generic map (fmt => work.short_format)
    port map (clk => clk, rxd => txd, locked => locked, length => rx_len);

  process is
    alias tx_active is << signal .framer_tb.tx.active : boolean >>;
    alias tx_busy is << signal .framer_tb.tx.busy : bit >>;
    variable saw_sof : boolean := false;
  begin
    wait until clk = '1';
    send <= '1';
    wait until clk = '1';
    send <= '0';
    while busy = '1' or not saw_sof loop
      wait until clk = '1';
      saw_sof := saw_sof or field = default_format.SOF;
    end loop;
    assert len2 = BYTES report "standard deframer length" severity failure;

    -- Stall a second frame for a cycle, then hold the transmitter's busy
    -- output high without disturbing its internal state.
    send <= '1';
    wait until clk = '1';
    send <= '0';
    wait until clk = '1';
    tx_active <= force false when BYTES > 1 else true;
    wait for 1 ns;
    assert busy = '0' report "stalled frame still reports busy" severity failure;
    wait until clk = '1';
    tx_active <= release;
    tx_busy <= force out '1';
    wait for 1 ns;
    assert busy = '1' report "forced driving value not seen by the reader" severity failure;
    tx_busy <= release out;
    tx_active <= force in false;
    wait until clk = '1';
    tx_active <= release in;
    running <= false;
    wait for 10 ns;
    report "framer_default: PASS";
    finish;
  end process;
end architecture sim;
