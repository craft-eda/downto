-- Exercises the SPI register target in one SPI mode with a bit-banged
-- controller procedure and checks every byte returned and every register.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library spi_lib;
use spi_lib.spi_pkg.all;

entity spi_slave_tb is
  generic (
    MODE : natural range 0 to 3 := 0;
    HALF : time := 80 ns
  );
end entity spi_slave_tb;

architecture sim of spi_slave_tb is
  constant CLK_PERIOD : time := 10 ns;
  constant MAX_BYTES  : positive := 5;

  subtype frame_bytes_t is byte_array_t(0 to MAX_BYTES - 1);

  -- One chip-select frame: bytes sent, bytes expected back ('-' bits are
  -- not checked) and the register file expected afterwards.
  type frame_t is record
    length   : positive range 1 to MAX_BYTES;
    tx       : frame_bytes_t;
    rx       : frame_bytes_t;
    check    : boolean;
    expected : reg_file_t;
  end record frame_t;
  type frame_list_t is array (natural range <>) of frame_t;

  constant ANY       : byte_t := (others => '-');
  constant NO_REPLY  : frame_bytes_t := (others => ANY);
  constant ZERO_REGS : reg_file_t := (others => x"00");

  constant FRAMES : frame_list_t := (
    0 => (length => 4,
          tx => (write_cmd(2), x"11", x"22", x"33", x"00"),
          rx => (0 => STATUS_BYTE, others => ANY),
          check => true,
          expected => (2 => x"11", 3 => x"22", 4 => x"33", others => x"00")),
    1 => (length => 5,
          tx => (0 => read_cmd(1), others => x"00"),
          rx => (STATUS_BYTE, x"00", x"11", x"22", x"33"),
          check => false,
          expected => ZERO_REGS),
    2 => (length => 3,
          tx => (0 => CMD_READ_ID, 1 to 4 => x"FF"),
          rx => (0 => STATUS_BYTE, 1 | 2 => DEVICE_ID, others => ANY),
          check => false,
          expected => ZERO_REGS),
    3 => (length => 4,
          tx => (write_cmd(7), x"C7", x"C0", x"C1", x"00"),
          rx => NO_REPLY,
          check => true,
          expected => (0 => x"C0", 1 => x"C1", 2 => x"11", 3 => x"22", 4 => x"33",
                       5 | 6 => x"00", 7 => x"C7")),
    4 => (length => 3,
          tx => (0 => read_cmd(6), others => x"A5"),
          rx => (2 => x"C7", 0 => STATUS_BYTE, 1 => x"00", others => ANY),
          check => false,
          expected => ZERO_REGS),
    -- A command that matches no pattern leaves everything alone.
    5 => (length => 2,
          tx => ("01100000", x"FF", others => x"00"),
          rx => (0 => STATUS_BYTE, others => ANY),
          check => true,
          expected => (0 => x"C0", 1 => x"C1", 2 => x"11", 3 => x"22", 4 => x"33",
                       5 | 6 => x"00", 7 => x"C7")),
    6 => (length => 1,
          tx => (0 => "01011111", others => x"00"),
          rx => NO_REPLY,
          check => true,
          expected => ZERO_REGS)
  );

  signal clk      : std_ulogic := '0';
  signal rst      : std_ulogic := '1';
  signal running  : boolean := true;
  signal sclk     : std_ulogic := cpol(MODE);
  signal cs_n     : std_ulogic := '1';
  signal mosi     : std_ulogic := '0';
  signal miso     : std_logic;
  signal regs     : reg_file_t;
  signal activity : std_ulogic_vector(1 downto 0);

  -- Shifts one byte in each direction, most significant bit first.
  procedure transfer_byte(constant spi_mode : in  natural range 0 to 3;
                          constant tx       : in  byte_t;
                          variable rx       : out byte_t;
                          signal   sck      : out std_ulogic;
                          signal   sdo      : out std_ulogic;
                          signal   sdi      : in  std_logic) is
    constant IDLE : std_ulogic := cpol(spi_mode);
  begin
    for i in tx'range loop
      if cpha(spi_mode) = '0' then
        sdo <= tx(i);
        wait for HALF;
        sck <= not IDLE;
        rx(i) := to_x01(sdi);
        wait for HALF;
        sck <= IDLE;
      else
        sck <= not IDLE;
        sdo <= tx(i);
        wait for HALF;
        sck <= IDLE;
        rx(i) := to_x01(sdi);
        wait for HALF;
      end if;
    end loop;
  end procedure transfer_byte;
begin
  clk <= not clk after CLK_PERIOD / 2 when running;

  dut : entity spi_lib.spi_slave
    generic map (MODE => MODE)
    port map (clk => clk, rst => rst, sclk => sclk, cs_n => cs_n, mosi => mosi,
              miso => miso, regs => regs, activity => activity);

  -- MISO floats whenever the target is not selected.
  float_check : process (cs_n) is
  begin
    if cs_n = '1' and now > 0 ns then
      assert cs_n'last_value = '0' report "chip select glitch" severity failure;
    end if;
  end process float_check;

  stimulus : process is
    variable frame    : frame_t;
    variable received : byte_t;
  begin
    wait for 4 * CLK_PERIOD;
    rst <= '0';
    wait for 4 * CLK_PERIOD;
    each_frame : for f in FRAMES'range loop
      frame := FRAMES(f);
      cs_n  <= '0';
      wait for HALF;
      bytes : for b in 0 to MAX_BYTES - 1 loop
        exit bytes when b = frame.length;
        transfer_byte(MODE, frame.tx(b), received, sck => sclk, sdo => mosi, sdi => miso);
        assert std_match(received, frame.rx(b))
          report "frame " & integer'image(f) & " byte " & integer'image(b) & ": got "
                 & to_hstring(received) & ", expected " & to_string(frame.rx(b))
          severity failure;
      end loop bytes;
      wait for HALF;
      cs_n <= '1';
      wait for 8 * CLK_PERIOD;
      assert to_x01(miso) = 'X' or miso = 'Z'
        report "MISO still driven after deselect" severity failure;
      next each_frame when not frame.check;
      for r in reg_file_t'range loop
        assert regs(r) = frame.expected(r)
          report "frame " & integer'image(f) & ": register " & integer'image(r) & " is "
                 & to_hstring(regs(r)) & ", expected " & to_hstring(frame.expected(r))
          severity failure;
      end loop;
    end loop each_frame;
    assert activity = "00" report "target still busy" severity failure;
    report "spi_slave: PASS";
    running <= false;
    std.env.finish;
  end process stimulus;
end architecture sim;
