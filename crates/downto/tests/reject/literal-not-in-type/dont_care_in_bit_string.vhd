entity opcode_rom is
  port (
    addr : in  natural range 0 to 3;
    op   : out bit_vector(7 downto 0)
  );
end entity opcode_rom;

architecture rtl of opcode_rom is
  type rom_t is array (0 to 3) of bit_vector(7 downto 0);
  constant ROM : rom_t := (
    0 => x"00",
    1 => x"3C",
    2 => b"1010_X101",
    3 => x"FF"
  );
begin
  op <= ROM(addr);
end architecture rtl;

-- Opcode 2 is the compare instruction; its low nibble selects the
-- condition code evaluated by the branch unit.
-- Entries 0 and 3 are reserved as no-op and halt.
