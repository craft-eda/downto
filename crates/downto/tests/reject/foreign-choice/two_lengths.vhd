entity frame_check is
  port (
    head : in  bit_vector(1 downto 0);
    tail : in  bit;
    ok   : out boolean
  );
end entity;

architecture rtl of frame_check is
begin
  check : process (head, tail)
  begin
    case head & tail is
      when "101"  => ok <= true;
      when "1011" => ok <= true;
      when others => ok <= false;
    end case;
  end process;
end architecture;

entity frame_check_top is
end entity;

architecture sim of frame_check_top is
  signal head : bit_vector(1 downto 0);
  signal tail : bit;
  signal ok : boolean;
begin
  dut : entity work.frame_check port map (head => head, tail => tail, ok => ok);
end architecture;
