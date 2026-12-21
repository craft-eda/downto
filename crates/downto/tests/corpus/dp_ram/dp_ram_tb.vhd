library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;
use work.ram_words_pkg.all;

entity dp_ram_tb is
  generic (DEPTH : positive := 64);
end entity dp_ram_tb;

architecture sim of dp_ram_tb is
  signal clk : std_ulogic := '0';
  signal en, we_a : std_ulogic := '0';
  signal addr_a, addr_b : natural range 0 to DEPTH - 1 := 0;
  signal byte_in, byte_a, byte_b, scratch_a : byte_t;
  signal desc_in, desc_a, desc_b : descriptor_t;

  -- The word written to each byte address, and the descriptor written at
  -- each byte address (each descriptor entry keeps the last of its four).
  function new_byte(address : natural) return byte_t is
  begin
    return std_ulogic_vector(to_unsigned((address * 13 + 5) mod 256, 8));
  end function;

  function new_descriptor(address : natural) return descriptor_t is
  begin
    return (base => to_unsigned(address, 16), length => address mod 4096, kind => 'w',
            valid => true);
  end function;
begin
  clk <= not clk after 5 ns;

  bytes : entity work.dp_ram
    generic map (word_t => byte_t, DEPTH => DEPTH, init => byte_pattern)
    port map (
      clk_a => clk, en_a => en, we_a => we_a, addr_a => addr_a, din_a => byte_in, dout_a => byte_a,
      clk_b => clk, en_b => en, we_b => '0', addr_b => addr_b, din_b => x"00", dout_b => byte_b);

  scratch : entity work.dp_ram
    generic map (word_t => byte_t, DEPTH => 16, init => zero_byte, READ_FIRST => false)
    port map (
      clk_a => clk, en_a => en, we_a => we_a, addr_a => addr_a mod 16, din_a => byte_in,
      dout_a => scratch_a,
      clk_b => clk, en_b => en, we_b => '0', addr_b => addr_b mod 16, din_b => x"00", dout_b => open);

  descriptors : entity work.dp_ram
    generic map (word_t => descriptor_t, DEPTH => DEPTH / 4, init => descriptor_at)
    port map (
      clk_a => clk, en_a => en, we_a => we_a, addr_a => addr_a / 4, din_a => desc_in, dout_a => desc_a,
      clk_b => clk, en_b => en, we_b => '0', addr_b => addr_b / 4, din_b => EMPTY_DESCRIPTOR,
      dout_b => desc_b);

  stimulus : process is
    -- Byte (a * 7 + 3) mod 256 at address a, written out for a few addresses.
    type known_t is array (0 to 3) of byte_t;
    constant KNOWN : known_t := (x"03", x"0A", x"11", x"18");
  begin
    en <= '1';
    for a in 0 to DEPTH - 1 loop
      addr_b <= a;
      wait until rising_edge(clk);
      wait until rising_edge(clk);
      assert byte_b = byte_pattern(a) report "bad initial byte" severity error;
      if a <= KNOWN'high then
        assert byte_b = KNOWN(a) report "bad initial byte " & to_hstring(byte_b) severity error;
      end if;
      assert desc_b = descriptor_at(a / 4) report "bad initial descriptor" severity error;
    end loop;

    -- Write every address through port A. Port A of the read-first RAM
    -- returns the old byte, port A of the write-first scratch RAM the new.
    for a in 0 to DEPTH - 1 loop
      wait until falling_edge(clk);
      addr_a  <= a;
      byte_in <= new_byte(a);
      desc_in <= new_descriptor(a);
      we_a    <= '1';
      wait until rising_edge(clk);
      wait for 1 ns;
      assert byte_a = byte_pattern(a)
        report "port A read " & to_hstring(byte_a) & " at " & integer'image(a)
          & " while writing, expected the old byte" severity error;
      assert scratch_a = new_byte(a)
        report "write-first port A read " & to_hstring(scratch_a) & " at " & integer'image(a)
        severity error;
    end loop;
    wait until falling_edge(clk);
    we_a <= '0';

    -- Read everything back through port B.
    for a in 0 to DEPTH - 1 loop
      addr_b <= a;
      wait until rising_edge(clk);
      wait for 1 ns;
      assert byte_b = new_byte(a)
        report "port B read " & to_hstring(byte_b) & " at " & integer'image(a) severity error;
      assert desc_b = new_descriptor(4 * (a / 4) + 3)
        report "bad descriptor at " & integer'image(a / 4) severity error;
    end loop;
    report "dp_ram: PASS";
    finish;
  end process stimulus;
end architecture sim;
