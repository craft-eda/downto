package crc_ccitt is new work.crc_profile_pkg;

package crc32_ieee is new work.crc_profile_pkg
  generic map (
    WIDTH   => 32,
    POLY    => x"04C1_1DB7",
    INIT    => 32x"FFFF_FFFF",
    XOR_OUT => 32sx"F",
    REFLECT => true
  );

library ieee;
use ieee.std_logic_1164.all;

-- Byte-serial CRC generator for any profile.
entity crc_engine is
  generic (package profile is new work.crc_profile_pkg generic map (<>));
  port (
    clk       : in  std_ulogic;
    start     : in  std_ulogic;
    byte_en   : in  std_ulogic;
    byte      : in  bit_vector(7 downto 0);
    \crc/out\ : out profile.crc_t
  );
end entity crc_engine;

architecture rtl of crc_engine is
  signal state : profile.crc_t := profile.INIT_N;
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      if ?? start then
        state <= profile.INIT_N;
      elsif ?? byte_en then
        state <= profile.step(state, byte);
      end if;
    end if;
  end process;

  \crc/out\ <= profile.finish(state);
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

-- Frame checker for any CRC profile; accepts when the residue matches.
entity crc_checker is
  generic (
    package profile is new work.crc_profile_pkg generic map (<>);
    FRAME_BYTES : positive := 4
  );
  port (
    clk   : in  std_ulogic;
    valid : in  std_ulogic;
    byte  : in  bit_vector(7 downto 0);
    good  : out boolean
  );
end entity crc_checker;

architecture rtl of crc_checker is
  constant CRC_BYTES : positive := profile.WIDTH / 8;
  signal crc   : profile.crc_t := profile.INIT_N;
  signal count : natural range 0 to FRAME_BYTES + CRC_BYTES := 0;
  signal tail  : bit_vector(profile.WIDTH - 1 downto 0) := (others => '0');
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      if valid = '1' then
        if count < FRAME_BYTES then
          crc <= profile.step(crc, byte);
        else
          tail <= (tail sll 8) or ((1 to profile.WIDTH - 8 => '0') & byte);
        end if;
        if count = FRAME_BYTES + CRC_BYTES - 1 then
          count <= 0;
        else
          count <= count + 1;
        end if;
      end if;
    end if;
  end process;

  good <= count = 0 and tail = profile.finish(crc);
end architecture rtl;

-- Additive scrambler; the polynomial taps are applied with rotates.
entity scrambler is
  generic (SEED : bit_vector(6 downto 0) := 7b"1011101");
  port (
    clk  : in  bit;
    din  : in  bit_vector(7 downto 0);
    dout : out bit_vector(7 downto 0)
  );
end entity scrambler;

architecture rtl of scrambler is
  signal lfsr : bit_vector(6 downto 0) := SEED;
begin
  process (clk) is
    variable s : bit_vector(6 downto 0);
    variable k : bit_vector(7 downto 0);
  begin
    if clk'event and clk = '1' then
      s := lfsr;
      for i in k'range loop
        k(i) := s(6) xor s(3);
        s := s rol 1;
        s(0) := k(i);
      end loop;
      lfsr <= s;
      dout <= din xor k;
    end if;
  end process;
end architecture rtl;
