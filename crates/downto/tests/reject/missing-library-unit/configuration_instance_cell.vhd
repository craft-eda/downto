entity parity_unit is
  generic (WIDTH : positive := 8);
  port (data : in bit_vector(WIDTH - 1 downto 0); odd : out bit);
end entity parity_unit;

architecture rtl of parity_unit is
begin
  odd <= xor data;
end architecture rtl;

configuration parity_cfg of parity_unit is
  for rtl
  end for;
end configuration parity_cfg;
