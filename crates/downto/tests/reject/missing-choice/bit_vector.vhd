entity seg_driver is
  port (
    digit : in  bit_vector(2 downto 0);
    segs  : out bit_vector(6 downto 0)
  );
end entity seg_driver;

architecture rtl of seg_driver is
begin
  table : process (digit) is
  begin
    case digit is
      when "000" => segs <= "0111111";
      when "001" => segs <= "0000110";
      when "010" => segs <= "1011011";
      when "011" => segs <= "1001111";
      when "100" => segs <= "1100110";
      when "101" => segs <= "1101101";
      when "110" => segs <= "1111101";
    end case;
  end process table;
end architecture rtl;

entity seg_top is
end entity seg_top;

architecture sim of seg_top is
  signal digit : bit_vector(2 downto 0) := "000";
  signal segs  : bit_vector(6 downto 0);
begin
  u : entity work.seg_driver port map (digit => digit, segs => segs);
end architecture sim;
