entity datapath is
  port (
    a, b  : in  bit_vector(7 downto 0);
    op    : in  bit;
    y     : out bit_vector(7 downto 0)
  );
end entity datapath;

architecture structural of datapath is
  component alu8 is
    port (a, b : in bit_vector(7 downto 0); op : in bit; y : out bit_vector(7 downto 0));
  end component alu8;
begin
  unit : component alu8 port map (a => a, b => b, op => op, y => y);
end architecture structural;

configuration datapath_cfg of datapath is
  for structural
    for unit : alu8
      use entity cores.alu8(rtl);
    end for;
  end for;
end configuration datapath_cfg;

configuration datapath_fallback of datapath is
  for structural
  end for;
end configuration datapath_fallback;
