library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.textio.all;
use work.trace_types.all;

entity trace_tb is
  generic (
    DEPTH      : positive := 4;
    START_ADDR : string   := "64";
    FIRST_KIND : string   := "write"
  );
end entity trace_tb;

architecture sim of trace_tb is
  type stamp_file is file of integer;
  type event_kind_file is file of access_kind;

  constant BASE  : natural     := natural'value(START_ADDR);
  constant FIRST : access_kind := access_kind'value(FIRST_KIND);

  signal clk   : std_ulogic := '0';
  signal valid : std_ulogic := '0';
  signal wr    : std_ulogic := '0';
  signal addr  : unsigned(7 downto 0) := (others => '0');
  signal data  : std_ulogic_vector(15 downto 0) := (others => '0');
  signal drain : std_ulogic := '0';
begin
  clk <= not clk after 5 ns;

  dut : entity work.bus_tracer
    generic map (DEPTH => DEPTH, LOG_NAME => "trace_tb.log")
    port map (clk, valid, wr, addr, data, drain);

  stimulus : process is
    alias recorded is << signal .trace_tb.dut.recorded : natural >>;
    alias pending is << signal .trace_tb.dut.pending : natural >>;
    file stamps : stamp_file;
    file kinds  : event_kind_file;
    variable stamp   : integer;
    variable kind    : access_kind;
    variable entries : natural := 0;
  begin
    file_open(stamps, "trace_tb_stamps.bin", write_mode);
    file_open(kinds, "trace_tb_kinds.bin", write_mode);
    for i in 0 to 2 * DEPTH - 1 loop
      wait until falling_edge(clk);
      valid <= '1' when i mod 3 /= 2 else '0';
      wr    <= '1' when FIRST = write and i mod 2 = 0 else '0';
      addr  <= to_unsigned(BASE + i, 8);
      data  <= std_ulogic_vector(to_unsigned(i * 4099, 16));
      write(stamps, now / 1 ns);
      write(kinds, FIRST);
    end loop;
    wait until falling_edge(clk);
    valid <= '0';
    drain <= '1';
    file_close(stamps);
    file_close(kinds);
    wait for 1 ns;
    assert pending = minimum(recorded, DEPTH)
      report "trace holds " & integer'image(pending) & " entries" severity error;

    file_open(stamps, "trace_tb_stamps.bin", read_mode);
    file_open(kinds, "trace_tb_kinds.bin", read_mode);
    while not endfile(stamps) loop
      read(stamps, stamp);
      read(kinds, kind);
      entries := entries + 1;
      assert kind = FIRST severity error;
    end loop;
    file_close(stamps);
    file_close(kinds);
    assert entries = 2 * DEPTH report "stamp file length" severity error;
    std.env.finish;
  end process stimulus;
end architecture sim;
