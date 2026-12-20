-- Sends frames through a Manchester encoder, a delaying channel and the
-- decoder, and checks the bytes and frame boundaries that come out.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.line_pkg.all;

entity manchester_tb is
  generic (
    OVERSAMPLE : positive  := 8;
    CLOCK_FREQ : frequency := 100 MHz;
    CHANNEL    : time      := 37 ns
  );
end entity manchester_tb;

architecture sim of manchester_tb is
  constant CLK_PERIOD : time := period(CLOCK_FREQ);
  constant BIT_TIME   : time := OVERSAMPLE * CLK_PERIOD;

  type frame_t is record
    first  : natural;
    length : positive;
  end record frame_t;
  type frame_list_t is array (natural range <>) of frame_t;

  constant DATA : byte_array_t := (
    x"D5", x"00", x"FF", x"3C", x"81",
    x"55", x"AA", x"D5", x"D5", x"01", x"02", x"04", x"08", x"10", x"20", x"40", x"80",
    x"E7");
  constant FRAMES : frame_list_t := ((0, 5), (5, 12), (first => 17, length => 1));

  signal clk       : std_ulogic := '0';
  signal rst       : std_ulogic := '1';
  signal running   : boolean := true;
  signal in_data   : byte_t := x"00";
  signal in_valid  : std_ulogic := '0';
  signal in_ready  : std_ulogic;
  signal tx_line   : std_ulogic;
  signal rx_line   : std_ulogic;
  signal busy      : std_ulogic;
  signal out_data  : byte_t;
  signal out_valid : std_ulogic;
  signal out_end   : std_ulogic;
  signal locked    : std_ulogic;
  signal frames_rx : natural := 0;
begin
  clk <= not clk after CLK_PERIOD / 2 when running;
  rst <= '0' after 4 * CLK_PERIOD;

  enc : entity work.manchester_enc
    generic map (OVERSAMPLE => OVERSAMPLE)
    port map (clk => clk, rst => rst, in_data => in_data, in_valid => in_valid,
              in_ready => in_ready, line_out => tx_line, busy => busy);

  rx_line <= transport tx_line after CHANNEL;

  dec : entity work.manchester_dec
    generic map (OVERSAMPLE => OVERSAMPLE)
    port map (clk => clk, rst => rst, line_in => rx_line, out_data => out_data,
              out_valid => out_valid, out_end => out_end, locked => locked);

  -- Mid-bit transitions are a bit apart, boundary transitions half a bit:
  -- the line never holds a level for longer than one bit while busy.
  pulse_width : process (tx_line) is
  begin
    if busy = '1' and busy'stable(2 * BIT_TIME) then
      assert tx_line'delayed'last_event <= BIT_TIME + CLK_PERIOD
        report "line held for " & time'image(tx_line'delayed'last_event)
        severity failure;
    end if;
  end process pulse_width;

  source : process is
  begin
    wait until rst = '0';
    for f in FRAMES'range loop
      for i in FRAMES(f).first to FRAMES(f).first + FRAMES(f).length - 1 loop
        in_data  <= DATA(i);
        in_valid <= '1';
        wait until rising_edge(clk) and in_ready = '1';
      end loop;
      in_valid <= '0';
      wait until busy = '0';
      -- The line must stay quiet between frames.
      wait for 3 * BIT_TIME;
      assert tx_line'stable(3 * BIT_TIME - CLK_PERIOD) and tx_line = '0'
        report "line not idle between frames" severity failure;
    end loop;
    wait;
  end process source;

  sink : process is
    variable expected : natural;
  begin
    for f in FRAMES'range loop
      expected := FRAMES(f).first;
      loop
        wait until rising_edge(clk) and (out_valid = '1' or out_end = '1');
        exit when out_end = '1';
        assert expected < FRAMES(f).first + FRAMES(f).length
          report "frame " & integer'image(f) & ": extra byte " & to_hstring(out_data)
          severity failure;
        assert out_data = DATA(expected)
          report "frame " & integer'image(f) & " byte " & integer'image(expected - FRAMES(f).first)
                 & ": got " & to_hstring(out_data) & ", expected " & to_hstring(DATA(expected))
          severity failure;
        expected := expected + 1;
      end loop;
      assert expected = FRAMES(f).first + FRAMES(f).length
        report "frame " & integer'image(f) & " ended after "
               & integer'image(expected - FRAMES(f).first) & " bytes"
        severity failure;
      frames_rx <= f + 1;
    end loop;
    assert locked = '0' report "receiver still locked" severity failure;
    report "manchester_codec: PASS";
    running <= false;
    std.env.finish;
  end process sink;
end architecture sim;
