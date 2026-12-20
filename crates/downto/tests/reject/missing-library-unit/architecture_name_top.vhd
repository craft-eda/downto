entity button_events is
  generic (COUNT : positive := 4);
  port (
    clk     : in  bit;
    buttons : in  bit_vector(COUNT - 1 downto 0);
    pressed : out bit_vector(COUNT - 1 downto 0);
    released : out bit_vector(COUNT - 1 downto 0)
  );
end entity button_events;

architecture rtl of button_events is
begin
  per_button : for i in buttons'range generate
    det : entity work.edge_detect(registered)
      port map (
        clk  => clk,
        sig  => buttons(i),
        rise => pressed(i),
        fall => released(i)
      );
  end generate per_button;
end architecture rtl;
