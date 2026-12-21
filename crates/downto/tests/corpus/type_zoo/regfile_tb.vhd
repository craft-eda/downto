library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library zoo;
use zoo.zoo_types_pkg.all;

entity regfile_tb is
  generic (
    REGS  : positive := 8;
    WIDTH : positive := 16
  );
end entity regfile_tb;

architecture sim of regfile_tb is
  constant PROGRAM : bank_t := (
    0 => (others => x"0000"),
    1 => (x"1111", x"2222", x"3333", x"4444", others => x"FFFF"),
    2 => (0 to 3 => x"00FF", 4 to 7 => x"FF00"),
    3 => (7 downto 4 => x"0F0F", 3 downto 0 => x"F0F0"));
  constant LOOP_FLAGS : countdown_table := (15 downto 8 => true, others => false);
  constant MIX : mixed_t := mixed_t'succ(idle);

  signal clk      : std_ulogic := '0';
  signal we       : std_ulogic_vector(0 to 1) := "00";
  signal waddr    : word_vector(0 to 1)(7 downto 0) := (others => x"00");
  signal wdata    : word_vector(0 to 1)(WIDTH - 1 downto 0) := (others => (others => '0'));
  signal raddr    : word_vector(0 to 2)(7 downto 0) := (others => x"00");
  signal rdata    : word_vector(0 to 2)(WIDTH - 1 downto 0);
  signal conflict : rlogic7;
  signal done     : boolean := false;
begin
  assert trace(IDENTITY3) = 3 severity failure;
  assert sum_list((1, 2, 3, 4)) = 10 severity failure;
  assert CYCLE_COST(store) = 3 and MIX = 'A' severity failure;
  assert no_index'high < no_index'low report "null range expected" severity failure;
  assert countdown'left = 15 and not countdown'ascending severity failure;
  assert ratio'high = 1.0 and voltage'low = -5.0 severity failure;
  assert CTRL_REG.info.bits'length = 8 and NO_NAME'length = 0 severity failure;

  clk <= not clk after period_of(BOARD.clock) / 2 when not done;

  dut : entity work.regfile
    generic map (REGS => REGS, WIDTH => WIDTH, READ_PORTS => 3)
    port map (clk, we, waddr, wdata, raddr, rdata, conflict);

  stimulus : process is
    file dump : int_file;
    variable bank : natural := 1;
  begin
    file_open(dump, "regfile_dump.bin", write_mode);
    for slot in PROGRAM(bank)'range loop
      exit when slot >= REGS;
      we <= "10";
      waddr(0) <= std_ulogic_vector(to_unsigned(slot, 8));
      wdata(0) <= std_ulogic_vector(resize(unsigned(PROGRAM(bank)(slot)), WIDTH));
      wait until rising_edge(clk);
    end loop;
    we <= "11";
    waddr <= (x"01", x"01");
    wait until falling_edge(clk);
    assert conflict = '1' report "write conflict not flagged" severity error;
    we <= "00";
    for r in 0 to REGS - 1 loop
      raddr <= (others => std_ulogic_vector(to_unsigned(r, 8)));
      wait until falling_edge(clk);
      write(dump, to_integer(unsigned(rdata(2))));
      assert conflict = 'Z' severity error;
    end loop;
    for c in countdown loop
      next when not LOOP_FLAGS(c);
      write(dump, integer(c));
    end loop;
    file_close(dump);
    done <= true;
    report "type_zoo: PASS";
    wait for period_of(BOARD.clock);
    std.env.finish;
  end process stimulus;
end architecture sim;
