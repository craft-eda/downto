entity msg_builder is
end entity msg_builder;

architecture sim of msg_builder is
  type string_ptr is access string;
  type message is record
    id   : natural;
    text : string_ptr;
  end record;
begin
  build : process is
    variable msg : message;
    variable len : natural;
  begin
    msg.id := 7;
    msg.text := new integer'(42);
    len := msg.text'length;
    report "message " & integer'image(msg.id) & " has " & integer'image(len) & " characters";
    deallocate(msg.text);
    wait;
  end process build;
end architecture sim;
