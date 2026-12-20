entity alu8 is
  port (a, b : in bit_vector(7 downto 0); op : in bit; y : out bit_vector(7 downto 0));
end entity alu8;

architecture rtl of alu8 is
begin
  y <= a and b when op = '0' else a or b;
end architecture rtl;
