return {
  contract = 1, version = "Grove 1",
  applied = { "communication:writing-in-controlled-english" },
  available = { "looper:*", "engineering:*", "communication:*", "process:*" },
  bare_names = { "looper", "engineering", "communication", "process" },
  kinds = {
    impl = { harness = "opencode", provider = "openai",
             model = "openai/gpt-6.3-astra", effort = "high" },
  },
}
