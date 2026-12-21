library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_bit.all;
use work.crc_ccitt;
use work.crc32_ieee;

entity frame_link_tb is
  generic (MESSAGE : string := "123456789");
end entity frame_link_tb;

architecture sim of frame_link_tb is
  constant CHECK16 : crc_ccitt.crc_t := crc_ccitt.of_string("123456789");
  constant CHECK32 : crc32_ieee.crc_t := crc32_ieee.of_string("123456789");
  constant FRAME32 : crc32_ieee.crc_t := crc32_ieee.of_string(MESSAGE);

  -- Arithmetic shifts on a two's-complement byte: scale down, scale up, rotate.
  function companding_ok return boolean is
    constant minus_six : bit_vector(7 downto 0) := 8sb"1010";
  begin
    return (minus_six sra 1) = 8sx"D"
       and (minus_six sla 2) = 8sb"101000"
       and (minus_six srl 4) = x"0F"
       and (minus_six ror 4) = x"AF";
  end function;

  signal clk     : std_ulogic := '0';
  signal sclk    : bit := '0';
  signal start   : std_ulogic := '1';
  signal byte_en : std_ulogic := '0';
  signal byte    : bit_vector(7 downto 0) := x"00";
  signal crc16   : crc_ccitt.crc_t;
  signal valid   : std_ulogic := '0';
  signal good    : boolean;
  signal scrambled, descrambled : bit_vector(7 downto 0);
  signal running : boolean := true;
begin
  assert CHECK16 = x"29B1" report "CRC-16/CCITT check value" severity failure;
  assert CHECK32 = x"CBF4_3926" report "CRC-32 check value" severity failure;
  assert companding_ok report "shift operators" severity failure;

  clk  <= not clk after 5 ns when running;
  sclk <= to_bit(clk);

  gen16 : entity work.crc_engine
    generic map (profile => crc_ccitt)
    port map (clk => clk, start => start, byte_en => byte_en, byte => byte, \crc/out\ => crc16);

  rx_check : entity work.crc_checker
    generic map (profile => crc32_ieee, FRAME_BYTES => MESSAGE'length)
    port map (clk, valid, byte, good);

  tx_scr : entity work.scrambler port map (sclk, byte, scrambled);
  rx_scr : entity work.scrambler port map (clk => sclk, din => scrambled, dout => descrambled);

  stimulus : process is
    variable frame : crc32_ieee.crc_t;
  begin
    wait until rising_edge(clk);
    start <= '0';
    for i in MESSAGE'range loop
      byte    <= bit_vector(to_unsigned(character'pos(MESSAGE(i)), 8));
      byte_en <= '1';
      valid   <= '1';
      wait until rising_edge(clk);
    end loop;
    byte_en <= '0';
    frame := FRAME32;
    for i in 3 downto 0 loop
      byte  <= frame(8 * i + 7 downto 8 * i);
      wait until rising_edge(clk);
    end loop;
    valid <= '0';
    wait until rising_edge(clk);
    assert good report "CRC-32 frame rejected" severity failure;
    if MESSAGE = "123456789" then
      assert crc16 = CHECK16 report "streamed CRC-16 differs" severity failure;
    end if;
    running <= false;
    -- The clock stops after its pending edge.
    wait for 10 ns;
    report "crc_link: PASS";
    std.env.finish;
  end process stimulus;
end architecture sim;
