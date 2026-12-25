entity nibble_flag is
  port (
    hi, lo : in  bit_vector(1 downto 0);
    flag   : out bit
  );
end entity;

architecture rtl of nibble_flag is
  subtype nibble is bit_vector(3 downto 0);
begin
  mark : process (hi, lo)
  begin
    case nibble'(hi & lo) is
      when "1010"  => flag <= '1';
      when "10101" => flag <= '1';
      when others  => flag <= '0';
    end case;
  end process;
end architecture;

entity nibble_flag_top is
end entity;

architecture sim of nibble_flag_top is
  signal hi, lo : bit_vector(1 downto 0);
  signal flag : bit;
begin
  dut : entity work.nibble_flag port map (hi => hi, lo => lo, flag => flag);
end architecture;
