-- Drives the flash sequencer against the flash model: identification,
-- status, program with busy polling, normal and fast reads, a rejected
-- program without write enable, and a sector erase.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

library seq_lib;
use seq_lib.flash_pkg.all;

entity flash_tb is
  generic (
    PP_LEN    : positive := 16;
    PP_ADDR   : natural  := 16#100#;
    READ_SKIP : natural  := 4);
end entity flash_tb;

architecture sim of flash_tb is
  constant PERIOD  : time     := 10 ns;
  constant MAX_LEN : positive := 256;

  type buffer_t is array (0 to MAX_LEN - 1) of byte_t;

  signal clk        : std_ulogic := '0';
  signal rst        : std_ulogic := '1';
  signal start      : std_ulogic := '0';
  signal cmd        : command_t  := cmd_none;
  signal addr       : unsigned(23 downto 0) := (others => '0');
  signal len        : natural range 0 to MAX_LEN := 0;
  signal busy       : std_ulogic;
  signal byte_index : natural range 0 to MAX_LEN;
  signal wdata      : byte_t;
  signal rvalid     : std_ulogic;
  signal rdata      : byte_t;
  signal sclk       : std_ulogic;
  signal cs_n       : std_ulogic;
  signal mosi       : std_ulogic;
  signal miso       : std_logic;
  signal commands   : natural;
  signal wbuf       : buffer_t := (others => x"00");
  signal rbuf       : buffer_t := (others => x"00");
  signal rcount     : natural  := 0;
  signal clear      : boolean  := false;
  signal done       : boolean  := false;
begin
  clk <= not clk after PERIOD / 2 when not done;

  ctrl : entity seq_lib.flash_ctrl
    generic map (MAX_LEN => MAX_LEN)
    port map (
      clk => clk, rst => rst, start => start, cmd => cmd, addr => addr, len => len,
      busy => busy, byte_index => byte_index, wdata => wdata, rvalid => rvalid,
      rdata => rdata, sclk => sclk, cs_n => cs_n, mosi => mosi, miso => miso);

  flash : entity work.flash_model
    port map (sclk => sclk, cs_n => cs_n, mosi => mosi, miso => miso, commands => commands);

  miso <= 'L';
  wdata <= wbuf(byte_index) when byte_index < MAX_LEN else x"00";

  capture : process (clk) is
  begin
    if rising_edge(clk) then
      if clear then
        rcount <= 0;
      elsif rvalid = '1' then
        rbuf(rcount) <= rdata;
        rcount       <= rcount + 1;
      end if;
    end if;
  end process capture;

  stimulus : process is
    variable issued : natural := 0;
    variable polls  : natural;
    variable s      : status_t;

    procedure run (c : in command_t; a : in natural := 0; n : in natural := 0) is
    begin
      clear <= true;
      wait until falling_edge(clk);
      clear <= false;
      cmd   <= c;
      addr  <= to_unsigned(a, 24);
      len   <= n;
      start <= '1';
      wait until falling_edge(clk);
      start <= '0';
      wait until falling_edge(clk) and busy = '0';
      issued := issued + 1;
      assert rcount = n or c = cmd_wren or c = cmd_pp or c = cmd_se
        report command_t'image(c) & ": " & natural'image(rcount) & " bytes read"
        severity failure;
    end procedure run;

    impure function read_status return status_t is
    begin
      return decode_status(rbuf(0));
    end function read_status;

    procedure wait_ready is
    begin
      polls := 0;
      loop
        run(cmd_rdsr, n => 1);
        polls := polls + 1;
        s     := read_status;
        exit when s /= in_progress;
        assert polls < 200 report "flash stays busy" severity failure;
      end loop;
      assert s = ready report "status after write: " & status_t'image(s) severity failure;
    end procedure wait_ready;

    procedure expect (offset : in natural; value : in byte_t; what : in string) is
    begin
      assert rbuf(offset) = value
        report what & " byte " & natural'image(offset) & ": " & to_hstring(rbuf(offset))
               & ", expected " & to_hstring(value)
        severity failure;
    end procedure expect;

    function pattern (i : natural) return byte_t is
    begin
      return std_ulogic_vector(to_unsigned((i * 17 + 3) mod 256, 8));
    end function pattern;
  begin
    for c in command_t loop
      assert command_of(opcode_of(c)) = c or c = cmd_none
        report "opcode table does not round-trip " & command_t'image(c) severity failure;
    end loop;

    wait until falling_edge(clk);
    rst <= '0';

    run(cmd_rdid, n => 3);
    for k in 0 to 2 loop
      expect(k, JEDEC_ID(23 - 8 * k downto 16 - 8 * k), "identification");
    end loop;

    run(cmd_rdsr, n => 1);
    assert read_status = ready report "not ready after reset" severity failure;
    run(cmd_wren);
    run(cmd_rdsr, n => 2);
    assert read_status = write_enabled and rbuf(1) = rbuf(0)
      report "write enable not latched: " & to_hstring(rbuf(0)) severity failure;

    for i in 0 to PP_LEN - 1 loop
      wbuf(i) <= pattern(i);
    end loop;
    run(cmd_pp, PP_ADDR, PP_LEN);
    wait_ready;
    assert polls > 1 report "program finished without a busy period" severity failure;
    report "program took " & natural'image(polls) & " status polls";

    run(cmd_read, PP_ADDR, PP_LEN);
    for i in 0 to PP_LEN - 1 loop
      expect(i, pattern(i), "read");
    end loop;
    run(cmd_fast_read, PP_ADDR + READ_SKIP, PP_LEN - READ_SKIP);
    for i in 0 to PP_LEN - READ_SKIP - 1 loop
      expect(i, pattern(i + READ_SKIP), "fast read");
    end loop;

    -- Without the write enable latch a program is ignored.
    run(cmd_pp, 16#1000#, 4);
    run(cmd_read, 16#1000#, 4);
    for i in 0 to 3 loop
      expect(i, x"FF", "unprogrammed");
    end loop;

    run(cmd_wren);
    run(cmd_se, PP_ADDR + 1);
    wait_ready;
    run(cmd_read, PP_ADDR, 4);
    for i in 0 to 3 loop
      expect(i, x"FF", "erased");
    end loop;

    wait until falling_edge(clk);
    assert commands = issued
      report "flash saw " & natural'image(commands) & " commands, issued "
             & natural'image(issued)
      severity failure;
    report "seq_forms_2008: PASS";
    done <= true;
    std.env.finish;
  end process stimulus;
end architecture sim;
