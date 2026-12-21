library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;

library crc_lib;
use crc_lib.crc_pkg.all;

entity crc_tb is
  generic (WORD_BYTES : positive := 4);
end entity crc_tb;

architecture sim of crc_tb is
  constant MESSAGE : string := "123456789...";
  constant WORDS   : positive := MESSAGE'length / WORD_BYTES;
  constant ONES    : std_ulogic_vector(31 downto 0) := (others => '1');

  function pack(s : string; first : positive) return std_ulogic_vector is
    variable w : std_ulogic_vector(8 * WORD_BYTES - 1 downto 0);
  begin
    for b in 0 to WORD_BYTES - 1 loop
      w(w'high - 8 * b downto w'high - 8 * b - 7) :=
        std_ulogic_vector(to_unsigned(character'pos(s(first + b)), 8));
    end loop;
    return w;
  end function pack;

  signal clk   : std_ulogic := '0';
  signal start : std_ulogic := '1';
  signal valid_word : std_ulogic := '0';
  signal valid_byte : std_ulogic := '0';
  signal word  : std_ulogic_vector(8 * WORD_BYTES - 1 downto 0);
  signal byte  : std_ulogic_vector(7 downto 0);
  signal wide_crc : std_ulogic_vector(31 downto 0);
  signal narrow_crc : std_ulogic_vector(31 downto 0);
  signal crc16 : std_ulogic_vector(15 downto 0);
  signal crc8  : std_ulogic_vector(7 downto 0);
begin
  assert MESSAGE'length mod WORD_BYTES = 0
    report "message must fill whole words" severity failure;

  clk <= not clk after 5 ns;

  wide : entity crc_lib.crc_gen
    generic map (
      POLY => CRC32_POLY, INIT => ONES, XOROUT => ONES,
      REFLECTED => true, DATA_WIDTH => 8 * WORD_BYTES
    )
    port map (clk => clk, start => start, valid => valid_word, data => word, crc => wide_crc);

  bank : entity crc_lib.crc_bank
    port map (
      clk => clk, start => start, valid => valid_byte, data => byte,
      crc32 => narrow_crc, crc16 => crc16, crc8 => crc8
    );

  -- Catalogue check values over "123456789" (CRC-32, CRC-16/CCITT-FALSE,
  -- CRC-8/SMBUS) and, for the whole message, values from an independent
  -- bitwise implementation (CRC-32 also from `cksum -o 3`).
  stimulus : process is
    variable failures : natural := 0;

    procedure expect(name : string; got, wanted : std_ulogic_vector) is
    begin
      if got /= wanted then
        failures := failures + 1;
      end if;
      assert got = wanted
        report name & " is " & to_hstring(got) & ", expected " & to_hstring(wanted)
        severity error;
    end procedure expect;
  begin
    wait until falling_edge(clk);
    start <= '0';
    for w in 0 to WORDS - 1 loop
      word <= pack(MESSAGE, MESSAGE'low + w * WORD_BYTES);
      for b in 0 to WORD_BYTES - 1 loop
        byte <= std_ulogic_vector(to_unsigned(character'pos(MESSAGE(MESSAGE'low + w * WORD_BYTES + b)), 8));
        valid_byte <= '1';
        valid_word <= '1' when b = 0 else '0';
        wait until falling_edge(clk);
        if w * WORD_BYTES + b = 8 then
          expect("CRC-32 of 123456789", narrow_crc, x"CBF43926");
          expect("CRC-16 of 123456789", crc16, x"29B1");
          expect("CRC-8 of 123456789", crc8, x"F4");
        end if;
      end loop;
    end loop;
    valid_byte <= '0';
    valid_word <= '0';
    wait until falling_edge(clk);
    expect("word-wide CRC-32", wide_crc, x"92D7373D");
    expect("bytewise CRC-32", narrow_crc, x"92D7373D");
    expect("CRC-16", crc16, x"48E9");
    expect("CRC-8", crc8, x"1A");
    if failures = 0 then
      report "crc_gen: PASS";
    end if;
    finish;
  end process stimulus;
end architecture sim;
