entity digit_mux is
  port (
    digit : in  natural range 0 to 3;
    anode : out bit_vector(3 downto 0)
  );
end entity;

architecture rtl of digit_mux is
begin
  scan : process (digit)
  begin
    case digit is
      when 0 => anode <= "0001";
      when 1 => anode <= "0010";
      when 2 => anode <= "0100";
      when 3 => anode <= "1000";
      when 4 => anode <= "0000";
    end case;
  end process;
end architecture;
