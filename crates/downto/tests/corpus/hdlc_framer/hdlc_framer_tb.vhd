-- Loops the HDLC transmitter into the receiver, optionally flipping one
-- line bit inside a chosen frame. Every received frame is logged to a text
-- file, which is read back at the end and compared line by line with the
-- log the frames should produce.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.textio.all;
use work.hdlc_pkg.all;

entity hdlc_framer_tb is
  generic (
    DIV     : positive := 1;
    CORRUPT : integer  := -1;
    LOGNAME : string   := "hdlc_framer_log.txt"
  );
end entity hdlc_framer_tb;

architecture sim of hdlc_framer_tb is
  constant CLK_PERIOD : time := 10 ns;

  type natural_array_t is array (natural range <>) of natural;
  constant LENGTHS : natural_array_t := (1, 5, 6, 16, 4);
  constant PAYLOAD : byte_array_t := (
    x"00",
    x"7E", x"7D", x"FF", x"FF", x"01",
    x"A5", x"55", x"55", x"55", x"55", x"5A",
    x"00", x"11", x"22", x"33", x"44", x"55", x"66", x"77",
    x"88", x"99", x"AA", x"BB", x"CC", x"DD", x"EE", x"FF",
    x"FF", x"FF", x"FF", x"FF");

  function first_byte(frame : natural) return natural is
    variable offset : natural := 0;
  begin
    for i in 0 to frame - 1 loop
      offset := offset + LENGTHS(i);
    end loop;
    return offset;
  end function first_byte;

  function frame_bytes(frame : natural) return byte_array_t is
    constant FIRST : natural := first_byte(frame);
  begin
    return PAYLOAD(FIRST to FIRST + LENGTHS(frame) - 1);
  end function frame_bytes;

  -- The start of a log line: frame index, FCS verdict and length.
  function header(index : natural; ok : boolean; length : natural) return string is
    constant LEN_IMAGE : string := integer'image(length);
  begin
    return "frame " & integer'image(index) & " ok=" & boolean'image(ok)(1) & " len="
           & (1 to 2 - LEN_IMAGE'length => ' ') & LEN_IMAGE;
  end function header;

  -- The log line of one received frame.
  function log_line(index : natural; ok : boolean; bytes : byte_array_t) return string is
    variable l      : line;
    variable result : string(1 to 64 + 3 * bytes'length);
    variable n      : natural;
  begin
    write(l, header(index, ok, bytes'length));
    for i in bytes'range loop
      write(l, ' ');
      hwrite(l, bytes(i));
    end loop;
    n := l'length;
    result(1 to n) := l.all;
    deallocate(l);
    return result(1 to n);
  end function log_line;

  procedure log_frame(file     f     : text;
                      constant index : in natural;
                      constant ok    : in boolean;
                      constant bytes : in byte_array_t) is
    variable l : line;
  begin
    write(l, log_line(index, ok, bytes));
    writeline(f, l);
  end procedure log_frame;

  signal clk       : std_ulogic := '0';
  signal rst       : std_ulogic := '1';
  signal running   : boolean := true;
  signal bit_en    : std_ulogic := '0';
  signal in_data   : byte_t := x"00";
  signal in_valid  : std_ulogic := '0';
  signal in_last   : std_ulogic := '0';
  signal in_ready  : std_ulogic;
  signal tx_bit    : std_ulogic;
  signal flip      : std_ulogic := '0';
  signal line_bit  : std_ulogic;
  signal out_data  : byte_t;
  signal out_valid : std_ulogic;
  signal out_end   : std_ulogic;
  signal out_ok    : std_ulogic;
  signal aborts    : natural;
  signal frames    : natural;
  signal logged    : natural := 0;
begin
  clk <= not clk after CLK_PERIOD / 2 when running;
  rst <= '0' after 3 * CLK_PERIOD;

  strobe : process (clk) is
    variable count : natural range 0 to DIV - 1 := 0;
  begin
    if rising_edge(clk) then
      bit_en <= '1' when count = 0 else '0';
      count  := (count + 1) mod DIV;
    end if;
  end process strobe;

  tx : entity work.hdlc_tx
    port map (clk => clk, rst => rst, bit_en => bit_en, in_data => in_data,
              in_valid => in_valid, in_last => in_last, in_ready => in_ready,
              tx_bit => tx_bit, frames => frames);

  line_bit <= tx_bit xor flip;

  rx : entity work.hdlc_rx
    port map (clk => clk, rst => rst, bit_en => bit_en, rx_bit => line_bit,
              out_data => out_data, out_valid => out_valid, out_end => out_end,
              out_ok => out_ok, aborts => aborts);

  feeder : process is
    variable bytes : natural;
  begin
    wait until rst = '0';
    for frame in LENGTHS'range loop
      bytes := first_byte(frame);
      for i in 0 to LENGTHS(frame) - 1 loop
        in_data  <= PAYLOAD(bytes + i);
        in_last  <= '1' when i = LENGTHS(frame) - 1 else '0';
        in_valid <= '1';
        wait until rising_edge(clk) and in_ready = '1';
        if frame = CORRUPT and i = 3 then
          flip <= '1';
          wait until rising_edge(clk) and bit_en = '1';
          wait until rising_edge(clk) and bit_en = '1';
          flip <= '0';
        end if;
      end loop;
      in_valid <= '0';
      -- Let a few idle flags pass between frames.
      wait until frames = frame + 1;
      for gap in 1 to 3 * 8 loop
        wait until rising_edge(clk) and bit_en = '1';
      end loop;
    end loop;
    wait;
  end process feeder;

  collector : process is
    file log_file    : text;
    variable buffer_v : byte_array_t(0 to 63);
    variable count    : natural := 0;
    variable index    : natural := 0;
  begin
    file_open(log_file, LOGNAME, write_mode);
    loop
      wait until rising_edge(clk);
      if out_valid = '1' then
        buffer_v(count) := out_data;
        count := count + 1;
      elsif out_end = '1' then
        log_frame(log_file, index, out_ok = '1', buffer_v(0 to count - 1));
        index  := index + 1;
        count  := 0;
        logged <= index;
      end if;
      exit when index = LENGTHS'length;
    end loop;
    file_close(log_file);
    wait;
  end process collector;

  checker : process is
    file log_file : text;
    variable status : file_open_status;
    variable l        : line;
    variable expected : line;
    variable index    : natural := 0;
  begin
    wait until logged = LENGTHS'length for 2 ms;
    assert logged = LENGTHS'length
      report "only " & integer'image(logged) & " frames received" severity failure;
    wait for CLK_PERIOD;
    file_open(status, log_file, LOGNAME, read_mode);
    assert status = open_ok report "cannot reopen " & LOGNAME severity failure;
    while not endfile(log_file) loop
      readline(log_file, l);
      if index = CORRUPT then
        -- The damaged bytes are not predicted, only the verdict and length.
        expected := new string'(header(index, false, LENGTHS(index)));
      else
        expected := new string'(log_line(index, true, frame_bytes(index)));
      end if;
      assert l.all(1 to expected'length) = expected.all
        report "log line " & integer'image(index) & " is """ & l.all & """, expected """
               & expected.all & """"
        severity failure;
      deallocate(l);
      deallocate(expected);
      index := index + 1;
    end loop;
    file_close(log_file);
    assert index = LENGTHS'length report "log has " & integer'image(index) & " lines"
      severity failure;
    assert aborts = 0 report "receiver saw an abort" severity failure;
    report "hdlc_framer: PASS";
    running <= false;
    std.env.finish;
  end process checker;
end architecture sim;
