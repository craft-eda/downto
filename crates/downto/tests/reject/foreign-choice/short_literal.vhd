entity opcode_decode is
  port (
    opcode : in  bit_vector(2 downto 0);
    branch : out boolean
  );
end entity;

architecture rtl of opcode_decode is
begin
  decode : process (opcode)
  begin
    case opcode is
      when "110"  => branch <= true;
      when "11"   => branch <= true;
      when others => branch <= false;
    end case;
  end process;
end architecture;

entity opcode_decode_top is
end entity;

architecture sim of opcode_decode_top is
  signal opcode : bit_vector(2 downto 0);
  signal branch : boolean;
begin
  dut : entity work.opcode_decode port map (opcode => opcode, branch => branch);
end architecture;
