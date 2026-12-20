-- Runs ROM and scratchpad transactions between the master and the device
-- model and checks presence, ROM and scratchpad contents and their CRCs.
library ieee;
use ieee.std_logic_1164.all;
use work.ow_pkg.all;

entity ow_master_tb is
  generic (
    SCALE          : positive := 8;
    DEVICE_PRESENT : boolean  := true
  );
end entity ow_master_tb;

architecture sim of ow_master_tb is
  constant CLOCKS_PER_US : positive := 50;
  constant CLK_PERIOD    : time := 1 us / CLOCKS_PER_US;
  constant DEVICE_ROM    : rom_id_t := make_rom(x"28", (x"A2", x"17", x"03", x"00", x"5C", x"01"));
  constant OTHER_ROM     : rom_id_t := make_rom(x"28", (x"A2", x"17", x"03", x"00", x"5C", x"02"));

  signal clk      : std_ulogic := '0';
  signal rst      : std_ulogic := '1';
  signal running  : boolean := true;
  signal do_reset : std_ulogic := '0';
  signal do_byte  : std_ulogic := '0';
  signal tx_byte  : byte_t := x"FF";
  signal busy     : std_ulogic;
  signal done     : std_ulogic;
  signal rx_byte  : byte_t;
  signal presence : std_ulogic;
  signal dq       : std_logic;
  signal resets   : natural := 0;
  signal commands : natural := 0;
begin
  clk <= not clk after CLK_PERIOD / 2 when running;
  rst <= '0' after 10 * CLK_PERIOD;
  dq  <= 'H';

  master : entity work.ow_master
    generic map (CLOCKS_PER_US => CLOCKS_PER_US, SCALE => SCALE)
    port map (clk => clk, rst => rst, do_reset => do_reset, do_byte => do_byte,
              tx_byte => tx_byte, busy => busy, done => done, rx_byte => rx_byte,
              presence => presence, dq => dq);

  with_device : if DEVICE_PRESENT generate
    device : entity work.ow_device_model
      generic map (ROM => DEVICE_ROM, SCALE => SCALE)
      port map (dq => dq, resets => resets, commands => commands);
  end generate with_device;

  control : process is
    variable rom     : rom_id_t;
    variable scratch : byte_array_t(0 to 8);
    variable byte    : byte_t;

    procedure bus_reset(variable found : out boolean) is
    begin
      do_reset <= '1';
      wait until rising_edge(clk);
      do_reset <= '0';
      wait until rising_edge(clk) and done = '1';
      found := presence = '1';
    end procedure bus_reset;

    procedure transfer(constant send : in byte_t; variable got : out byte_t) is
    begin
      tx_byte <= send;
      do_byte <= '1';
      wait until rising_edge(clk);
      do_byte <= '0';
      wait until rising_edge(clk) and done = '1';
      got := rx_byte;
    end procedure transfer;

    procedure send_bytes(constant bytes : in byte_array_t) is
      variable ignored : byte_t;
    begin
      for i in bytes'range loop
        transfer(bytes(i), ignored);
      end loop;
    end procedure send_bytes;

    procedure receive_bytes(variable bytes : out byte_array_t) is
    begin
      for i in bytes'range loop
        transfer(x"FF", bytes(i));
      end loop;
    end procedure receive_bytes;

    variable found : boolean;
  begin
    wait until rst = '0';
    wait until rising_edge(clk);

    bus_reset(found);
    assert found = DEVICE_PRESENT
      report "presence " & boolean'image(found) & ", expected " & boolean'image(DEVICE_PRESENT)
      severity failure;

    if not DEVICE_PRESENT then
      -- An empty bus reads as all ones.
      send_bytes((0 => CMD_READ_ROM));
      receive_bytes(rom);
      assert rom = (rom_id_t'range => x"FF") report "empty bus returned " & to_hex(rom)
        severity failure;
      report "onewire_master: PASS";
      running <= false;
      std.env.finish;
    end if;

    -- Read the ROM and check its CRC.
    send_bytes((0 => CMD_READ_ROM));
    receive_bytes(rom);
    assert rom = DEVICE_ROM report "ROM " & to_hex(rom) & ", expected " & to_hex(DEVICE_ROM)
      severity failure;
    assert crc8(rom) = x"00" report "ROM CRC residue nonzero" severity failure;

    -- Write three scratchpad bytes to every device.
    bus_reset(found);
    send_bytes((CMD_SKIP_ROM, CMD_WRITE_SCRATCH, x"19", x"E2", x"3F"));

    -- Read them back from this device by its ROM.
    bus_reset(found);
    send_bytes(CMD_MATCH_ROM & DEVICE_ROM & CMD_READ_SCRATCH);
    receive_bytes(scratch);
    assert scratch(2 to 4) = (x"19", x"E2", x"3F")
      report "scratchpad " & to_hex(scratch) severity failure;
    assert crc8(scratch) = x"00" report "scratchpad CRC " & to_hex(scratch) severity failure;

    -- Another ROM: the device stays silent and the bus reads all ones.
    bus_reset(found);
    send_bytes(CMD_MATCH_ROM & OTHER_ROM & CMD_READ_SCRATCH);
    receive_bytes(scratch(0 to 1));
    assert scratch(0 to 1) = (0 to 1 => x"FF") report "unaddressed device answered"
      severity failure;

    bus_reset(found);
    assert resets = 5 report integer'image(resets) & " resets seen" severity failure;
    assert commands = 4 report integer'image(commands) & " commands seen" severity failure;
    report "onewire_master: PASS";
    running <= false;
    std.env.finish;
  end process control;
end architecture sim;
