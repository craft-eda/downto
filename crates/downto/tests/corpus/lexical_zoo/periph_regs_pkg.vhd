/* Register map of a small timer/GPIO peripheral.
   Offsets are byte addresses; reset values follow the datasheet table
   "Reset state" -- including the reserved bits. */
LIBRARY IEEE;
USE IEEE.STD_LOGIC_1164.ALL;
use ieee.NUMERIC_STD.all;

Package Periph_Regs_Pkg IS
  constant BUS_BYTES      : positive := 2#100#;
  constant ADDR_SPACE     : natural  := 16#FF_FF# + 1;
  constant MAX_PRESCALE   : natural  := 8#777#;
  constant SCALE_FACTOR   : real     := 16#F.8#E1;
  constant HALF_STEP      : real     := 2#1.1#E3;
  constant TOLERANCE      : real     := 1.5E-3;
  constant AVOGADRO_LIKE  : real     := 6.022_140_76e+23;
  constant KILO           : integer  := 1E3;
  constant BIG_TIMEOUT    : time     := 16#10# us;

  constant \Reset Value\  : std_ulogic_vector(31 downto 0) := X"DEAD_BEEF";
  constant \ctrl.mask\    : std_ulogic_vector(11 downto 0) := 12UX"F";
  constant \trim\         : std_ulogic_vector(7 downto 0)  := 8SB"101";
  constant \year\         : std_ulogic_vector(6 downto 0)  := 7D"99";
  constant \perm\         : std_ulogic_vector(5 downto 0)  := O"17";
  constant \pattern\      : std_ulogic_vector(7 downto 0)  := B"1010_1010";
  constant \nibble\       : std_ulogic_vector(3 downto 0)  := SX"F";
  constant \tri\          : std_ulogic_vector(7 downto 0)  := 8UX"Z";
  constant \wide\         : std_ulogic_vector(9 downto 0)  := 10SX"F0";
  constant \Back\\Slash\  : character := '\';

  constant QUOTE          : character := ''';
  constant DQUOTE         : character := '"';
  constant SPACE          : character := ' ';
  constant BANNER         : string := "periph ""v1.2"" -- not a comment /* nor this */";
  constant EMPTY          : string := "";

  type reg_id_t is (\CTRL\, \STATUS\, \Prescale\, \gpio out\, \gpio in\, \irq-mask\);
  type offsets_t is array (reg_id_t) of natural;
  constant OFFSET : offsets_t := (
    \CTRL\      => 16#00#,
    \STATUS\    => 16#04#,
    \Prescale\  => 16#08#,
    \gpio out\  => 16#0C#,
    \gpio in\   => 16#10#,
    \irq-mask\  => 16#14#);
  type resets_t is array (reg_id_t) of std_ulogic_vector(31 downto 0);
  constant RESET_OF : resets_t := (
    \CTRL\     => x"0000_0001",
    \STATUS\   => (others => '0'),
    \Prescale\ => 20UX"0" & \ctrl.mask\,
    \gpio out\ => x"0000" & 8X"00" & \pattern\,
    \irq-mask\ => (others => '1'),
    others     => \Reset Value\);

  FUNCTION decode(addr : natural) return reg_id_t;
  function describe(id : reg_id_t) return string;
end PACKAGE periph_regs_pkg;

package BODY periph_regs_pkg is
  function decode(addr : natural) return reg_id_t is
  begin
    for r in reg_id_t loop
      if OFFSET(r) = addr mod 16#20# then return r; end if;
    end loop;
    return \STATUS\;
  end function DECODE;

  function describe(id : reg_id_t) return string is
  begin
    return QUOTE & reg_id_t'image(id) & QUOTE & SPACE & /* inline */ "@" &
           integer'image(OFFSET(id));
  end;
end package body;
