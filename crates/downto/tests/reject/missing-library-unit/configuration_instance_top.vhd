entity frame_check is
  port (
    header  : in  bit_vector(15 downto 0);
    payload : in  bit_vector(31 downto 0);
    trailer : in  bit;
    ok      : out bit
  );
end entity frame_check;

architecture rtl of frame_check is
  signal h_odd, p_odd : bit;
begin
  head_parity : configuration work.parity_cfg
    generic map (WIDTH => 16)
    port map (data => header, odd => h_odd);

  body_parity : configuration work.parity_config
    generic map (WIDTH => 32)
    port map (data => payload, odd => p_odd);

  ok <= not (h_odd xor p_odd xor trailer);
end architecture rtl;
