entity wrap_counter is
  port (
    count : in  natural range 0 to 3;
    carry : out bit
  );
end entity;

architecture rtl of wrap_counter is
begin
  look : process (count)
  begin
    case count + 1 is
      when 1 to 3 => carry <= '0';
      when 4      => carry <= '1';
    end case;
  end process;
end architecture;

entity wrap_counter_top is
end entity;

architecture sim of wrap_counter_top is
  signal count : natural range 0 to 3 := 0;
  signal carry : bit;
begin
  dut : entity work.wrap_counter port map (count => count, carry => carry);
end architecture;
