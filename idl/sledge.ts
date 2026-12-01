/**
 * Program IDL in camelCase format in order to be used in JS/TS.
 *
 * Note that this is only a type helper and is not the actual IDL. The original
 * IDL can be found at `target/idl/sledge.json`.
 */
export type Sledge = {
  "address": "6r2eQFQed2DD9PzfgQ3cf5SUkQC5JS4tsfgLw1xkaQR3",
  "metadata": {
    "name": "sledge",
    "version": "0.1.0",
    "spec": "0.1.0",
    "description": "Sledge: pari-mutuel prediction pools and team competitions for friend groups"
  },
  "instructions": [
    {
      "name": "arbitrate",
      "discriminator": [
        105,
        91,
        110,
        150,
        216,
        11,
        142,
        142
      ],
      "accounts": [
        {
          "name": "arbiter",
          "signer": true,
          "relations": [
            "config"
          ]
        },
        {
          "name": "config",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  102,
                  105,
                  103
                ]
              }
            ]
          }
        },
        {
          "name": "pool",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  112,
                  111,
                  111,
                  108
                ]
              },
              {
                "kind": "account",
                "path": "pool.creator",
                "account": "pool"
              },
              {
                "kind": "account",
                "path": "pool.nonce",
                "account": "pool"
              }
            ]
          }
        }
      ],
      "args": [
        {
          "name": "outcome",
          "type": {
            "defined": {
              "name": "outcome"
            }
          }
        }
      ]
    },
    {
      "name": "arbitrateContest",
      "discriminator": [
        181,
        157,
        252,
        151,
        125,
        231,
        20,
        222
      ],
      "accounts": [
        {
          "name": "arbiter",
          "signer": true,
          "relations": [
            "config"
          ]
        },
        {
          "name": "config",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  102,
                  105,
                  103
                ]
              }
            ]
          }
        },
        {
          "name": "contest",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  116,
                  101,
                  115,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "contest.creator",
                "account": "contest"
              },
              {
                "kind": "account",
                "path": "contest.nonce",
                "account": "contest"
              }
            ]
          }
        }
      ],
      "args": [
        {
          "name": "yes",
          "type": "u32"
        },
        {
          "name": "void",
          "type": "u32"
        }
      ]
    },
    {
      "name": "claim",
      "discriminator": [
        62,
        198,
        214,
        193,
        213,
        159,
        108,
        210
      ],
      "accounts": [
        {
          "name": "payer",
          "writable": true,
          "signer": true
        },
        {
          "name": "owner",
          "relations": [
            "position"
          ]
        },
        {
          "name": "config",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  102,
                  105,
                  103
                ]
              }
            ]
          }
        },
        {
          "name": "pool",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  112,
                  111,
                  111,
                  108
                ]
              },
              {
                "kind": "account",
                "path": "pool.creator",
                "account": "pool"
              },
              {
                "kind": "account",
                "path": "pool.nonce",
                "account": "pool"
              }
            ]
          },
          "relations": [
            "position"
          ]
        },
        {
          "name": "position",
          "writable": true
        },
        {
          "name": "rentReceiver",
          "writable": true
        },
        {
          "name": "ownerToken",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "account",
                "path": "owner"
              },
              {
                "kind": "account",
                "path": "tokenProgram"
              },
              {
                "kind": "account",
                "path": "mint"
              }
            ],
            "program": {
              "kind": "const",
              "value": [
                140,
                151,
                37,
                143,
                78,
                36,
                137,
                241,
                187,
                61,
                16,
                41,
                20,
                142,
                13,
                131,
                11,
                90,
                19,
                153,
                218,
                255,
                16,
                132,
                4,
                142,
                123,
                216,
                219,
                233,
                248,
                89
              ]
            }
          }
        },
        {
          "name": "vault",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  118,
                  97,
                  117,
                  108,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              }
            ]
          }
        },
        {
          "name": "mint"
        },
        {
          "name": "tokenProgram"
        },
        {
          "name": "associatedTokenProgram",
          "address": "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL"
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": []
    },
    {
      "name": "claimMember",
      "discriminator": [
        155,
        23,
        81,
        139,
        192,
        69,
        250,
        185
      ],
      "accounts": [
        {
          "name": "payer",
          "writable": true,
          "signer": true
        },
        {
          "name": "member"
        },
        {
          "name": "config",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  102,
                  105,
                  103
                ]
              }
            ]
          }
        },
        {
          "name": "contest",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  116,
                  101,
                  115,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "contest.creator",
                "account": "contest"
              },
              {
                "kind": "account",
                "path": "contest.nonce",
                "account": "contest"
              }
            ]
          },
          "relations": [
            "entry"
          ]
        },
        {
          "name": "entry",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  101,
                  110,
                  116,
                  114,
                  121
                ]
              },
              {
                "kind": "account",
                "path": "contest"
              },
              {
                "kind": "account",
                "path": "entry.leader",
                "account": "entry"
              }
            ]
          }
        },
        {
          "name": "memberToken",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "account",
                "path": "member"
              },
              {
                "kind": "account",
                "path": "tokenProgram"
              },
              {
                "kind": "account",
                "path": "mint"
              }
            ],
            "program": {
              "kind": "const",
              "value": [
                140,
                151,
                37,
                143,
                78,
                36,
                137,
                241,
                187,
                61,
                16,
                41,
                20,
                142,
                13,
                131,
                11,
                90,
                19,
                153,
                218,
                255,
                16,
                132,
                4,
                142,
                123,
                216,
                219,
                233,
                248,
                89
              ]
            }
          }
        },
        {
          "name": "vault",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  118,
                  97,
                  117,
                  108,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "contest"
              }
            ]
          }
        },
        {
          "name": "mint"
        },
        {
          "name": "tokenProgram"
        },
        {
          "name": "associatedTokenProgram",
          "address": "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL"
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": []
    },
    {
      "name": "collectContestFees",
      "discriminator": [
        217,
        84,
        62,
        71,
        231,
        154,
        234,
        248
      ],
      "accounts": [
        {
          "name": "payer",
          "writable": true,
          "signer": true
        },
        {
          "name": "config",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  102,
                  105,
                  103
                ]
              }
            ]
          }
        },
        {
          "name": "contest",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  116,
                  101,
                  115,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "contest.creator",
                "account": "contest"
              },
              {
                "kind": "account",
                "path": "contest.nonce",
                "account": "contest"
              }
            ]
          }
        },
        {
          "name": "vault",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  118,
                  97,
                  117,
                  108,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "contest"
              }
            ]
          }
        },
        {
          "name": "creator"
        },
        {
          "name": "creatorToken",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "account",
                "path": "creator"
              },
              {
                "kind": "account",
                "path": "tokenProgram"
              },
              {
                "kind": "account",
                "path": "mint"
              }
            ],
            "program": {
              "kind": "const",
              "value": [
                140,
                151,
                37,
                143,
                78,
                36,
                137,
                241,
                187,
                61,
                16,
                41,
                20,
                142,
                13,
                131,
                11,
                90,
                19,
                153,
                218,
                255,
                16,
                132,
                4,
                142,
                123,
                216,
                219,
                233,
                248,
                89
              ]
            }
          }
        },
        {
          "name": "treasury"
        },
        {
          "name": "treasuryToken",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "account",
                "path": "treasury"
              },
              {
                "kind": "account",
                "path": "tokenProgram"
              },
              {
                "kind": "account",
                "path": "mint"
              }
            ],
            "program": {
              "kind": "const",
              "value": [
                140,
                151,
                37,
                143,
                78,
                36,
                137,
                241,
                187,
                61,
                16,
                41,
                20,
                142,
                13,
                131,
                11,
                90,
                19,
                153,
                218,
                255,
                16,
                132,
                4,
                142,
                123,
                216,
                219,
                233,
                248,
                89
              ]
            }
          }
        },
        {
          "name": "mint"
        },
        {
          "name": "tokenProgram"
        },
        {
          "name": "associatedTokenProgram",
          "address": "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL"
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": []
    },
    {
      "name": "collectFees",
      "discriminator": [
        164,
        152,
        207,
        99,
        30,
        186,
        19,
        182
      ],
      "accounts": [
        {
          "name": "payer",
          "writable": true,
          "signer": true
        },
        {
          "name": "config",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  102,
                  105,
                  103
                ]
              }
            ]
          }
        },
        {
          "name": "pool",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  112,
                  111,
                  111,
                  108
                ]
              },
              {
                "kind": "account",
                "path": "pool.creator",
                "account": "pool"
              },
              {
                "kind": "account",
                "path": "pool.nonce",
                "account": "pool"
              }
            ]
          }
        },
        {
          "name": "vault",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  118,
                  97,
                  117,
                  108,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              }
            ]
          }
        },
        {
          "name": "creator"
        },
        {
          "name": "creatorToken",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "account",
                "path": "creator"
              },
              {
                "kind": "account",
                "path": "tokenProgram"
              },
              {
                "kind": "account",
                "path": "mint"
              }
            ],
            "program": {
              "kind": "const",
              "value": [
                140,
                151,
                37,
                143,
                78,
                36,
                137,
                241,
                187,
                61,
                16,
                41,
                20,
                142,
                13,
                131,
                11,
                90,
                19,
                153,
                218,
                255,
                16,
                132,
                4,
                142,
                123,
                216,
                219,
                233,
                248,
                89
              ]
            }
          }
        },
        {
          "name": "treasury"
        },
        {
          "name": "treasuryToken",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "account",
                "path": "treasury"
              },
              {
                "kind": "account",
                "path": "tokenProgram"
              },
              {
                "kind": "account",
                "path": "mint"
              }
            ],
            "program": {
              "kind": "const",
              "value": [
                140,
                151,
                37,
                143,
                78,
                36,
                137,
                241,
                187,
                61,
                16,
                41,
                20,
                142,
                13,
                131,
                11,
                90,
                19,
                153,
                218,
                255,
                16,
                132,
                4,
                142,
                123,
                216,
                219,
                233,
                248,
                89
              ]
            }
          }
        },
        {
          "name": "mint"
        },
        {
          "name": "tokenProgram"
        },
        {
          "name": "associatedTokenProgram",
          "address": "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL"
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": []
    },
    {
      "name": "createContest",
      "discriminator": [
        129,
        189,
        164,
        27,
        152,
        242,
        123,
        93
      ],
      "accounts": [
        {
          "name": "payer",
          "writable": true,
          "signer": true
        },
        {
          "name": "creator",
          "signer": true
        },
        {
          "name": "config",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  102,
                  105,
                  103
                ]
              }
            ]
          }
        },
        {
          "name": "contest",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  116,
                  101,
                  115,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "creator"
              },
              {
                "kind": "arg",
                "path": "args.nonce"
              }
            ]
          }
        },
        {
          "name": "vault",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  118,
                  97,
                  117,
                  108,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "contest"
              }
            ]
          }
        },
        {
          "name": "mint"
        },
        {
          "name": "tokenProgram"
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": [
        {
          "name": "args",
          "type": {
            "defined": {
              "name": "createContestArgs"
            }
          }
        }
      ]
    },
    {
      "name": "createEntry",
      "discriminator": [
        248,
        207,
        142,
        242,
        66,
        162,
        150,
        16
      ],
      "accounts": [
        {
          "name": "payer",
          "writable": true,
          "signer": true
        },
        {
          "name": "leader",
          "signer": true
        },
        {
          "name": "contest",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  116,
                  101,
                  115,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "contest.creator",
                "account": "contest"
              },
              {
                "kind": "account",
                "path": "contest.nonce",
                "account": "contest"
              }
            ]
          }
        },
        {
          "name": "entry",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  101,
                  110,
                  116,
                  114,
                  121
                ]
              },
              {
                "kind": "account",
                "path": "contest"
              },
              {
                "kind": "account",
                "path": "leader"
              }
            ]
          }
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": [
        {
          "name": "label",
          "type": "string"
        },
        {
          "name": "answersYes",
          "type": "u32"
        },
        {
          "name": "members",
          "type": {
            "vec": "pubkey"
          }
        },
        {
          "name": "shares",
          "type": {
            "vec": "u64"
          }
        }
      ]
    },
    {
      "name": "createPool",
      "discriminator": [
        233,
        146,
        209,
        142,
        207,
        104,
        64,
        188
      ],
      "accounts": [
        {
          "name": "payer",
          "docs": [
            "Pays rent and fees (the Sledge relayer for gasless users)."
          ],
          "writable": true,
          "signer": true
        },
        {
          "name": "creator",
          "signer": true
        },
        {
          "name": "config",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  102,
                  105,
                  103
                ]
              }
            ]
          }
        },
        {
          "name": "pool",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  112,
                  111,
                  111,
                  108
                ]
              },
              {
                "kind": "account",
                "path": "creator"
              },
              {
                "kind": "arg",
                "path": "args.nonce"
              }
            ]
          }
        },
        {
          "name": "vault",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  118,
                  97,
                  117,
                  108,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              }
            ]
          }
        },
        {
          "name": "mint"
        },
        {
          "name": "tokenProgram"
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": [
        {
          "name": "args",
          "type": {
            "defined": {
              "name": "createPoolArgs"
            }
          }
        }
      ]
    },
    {
      "name": "finalize",
      "discriminator": [
        171,
        61,
        218,
        56,
        127,
        115,
        12,
        217
      ],
      "accounts": [
        {
          "name": "pool",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  112,
                  111,
                  111,
                  108
                ]
              },
              {
                "kind": "account",
                "path": "pool.creator",
                "account": "pool"
              },
              {
                "kind": "account",
                "path": "pool.nonce",
                "account": "pool"
              }
            ]
          }
        }
      ],
      "args": []
    },
    {
      "name": "finalizeContest",
      "discriminator": [
        16,
        124,
        112,
        152,
        40,
        27,
        32,
        221
      ],
      "accounts": [
        {
          "name": "contest",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  116,
                  101,
                  115,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "contest.creator",
                "account": "contest"
              },
              {
                "kind": "account",
                "path": "contest.nonce",
                "account": "contest"
              }
            ]
          }
        }
      ],
      "args": []
    },
    {
      "name": "fundEntry",
      "discriminator": [
        163,
        189,
        193,
        120,
        223,
        0,
        156,
        37
      ],
      "accounts": [
        {
          "name": "member",
          "signer": true
        },
        {
          "name": "config",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  102,
                  105,
                  103
                ]
              }
            ]
          }
        },
        {
          "name": "contest",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  116,
                  101,
                  115,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "contest.creator",
                "account": "contest"
              },
              {
                "kind": "account",
                "path": "contest.nonce",
                "account": "contest"
              }
            ]
          },
          "relations": [
            "entry"
          ]
        },
        {
          "name": "entry",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  101,
                  110,
                  116,
                  114,
                  121
                ]
              },
              {
                "kind": "account",
                "path": "contest"
              },
              {
                "kind": "account",
                "path": "entry.leader",
                "account": "entry"
              }
            ]
          }
        },
        {
          "name": "memberToken",
          "docs": [
            "Only needed when the member's share is above zero (free contests need no token account)."
          ],
          "writable": true,
          "optional": true
        },
        {
          "name": "vault",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  118,
                  97,
                  117,
                  108,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "contest"
              }
            ]
          }
        },
        {
          "name": "mint"
        },
        {
          "name": "tokenProgram"
        }
      ],
      "args": []
    },
    {
      "name": "initializeConfig",
      "discriminator": [
        208,
        127,
        21,
        1,
        194,
        190,
        196,
        70
      ],
      "accounts": [
        {
          "name": "admin",
          "writable": true,
          "signer": true
        },
        {
          "name": "config",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  102,
                  105,
                  103
                ]
              }
            ]
          }
        },
        {
          "name": "mint"
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": [
        {
          "name": "arbiter",
          "type": "pubkey"
        },
        {
          "name": "treasury",
          "type": "pubkey"
        }
      ]
    },
    {
      "name": "object",
      "discriminator": [
        35,
        81,
        255,
        174,
        61,
        87,
        151,
        134
      ],
      "accounts": [
        {
          "name": "objector",
          "signer": true
        },
        {
          "name": "pool",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  112,
                  111,
                  111,
                  108
                ]
              },
              {
                "kind": "account",
                "path": "pool.creator",
                "account": "pool"
              },
              {
                "kind": "account",
                "path": "pool.nonce",
                "account": "pool"
              }
            ]
          }
        },
        {
          "name": "position"
        }
      ],
      "args": []
    },
    {
      "name": "objectResults",
      "discriminator": [
        7,
        109,
        53,
        105,
        183,
        112,
        7,
        99
      ],
      "accounts": [
        {
          "name": "objector",
          "signer": true
        },
        {
          "name": "contest",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  116,
                  101,
                  115,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "contest.creator",
                "account": "contest"
              },
              {
                "kind": "account",
                "path": "contest.nonce",
                "account": "contest"
              }
            ]
          },
          "relations": [
            "entry"
          ]
        },
        {
          "name": "entry",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  101,
                  110,
                  116,
                  114,
                  121
                ]
              },
              {
                "kind": "account",
                "path": "contest"
              },
              {
                "kind": "account",
                "path": "entry.leader",
                "account": "entry"
              }
            ]
          }
        }
      ],
      "args": []
    },
    {
      "name": "proposeOutcome",
      "discriminator": [
        147,
        78,
        55,
        89,
        179,
        236,
        26,
        248
      ],
      "accounts": [
        {
          "name": "resolver",
          "signer": true,
          "relations": [
            "pool"
          ]
        },
        {
          "name": "pool",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  112,
                  111,
                  111,
                  108
                ]
              },
              {
                "kind": "account",
                "path": "pool.creator",
                "account": "pool"
              },
              {
                "kind": "account",
                "path": "pool.nonce",
                "account": "pool"
              }
            ]
          }
        }
      ],
      "args": [
        {
          "name": "outcome",
          "type": {
            "defined": {
              "name": "outcome"
            }
          }
        }
      ]
    },
    {
      "name": "proposeResults",
      "discriminator": [
        216,
        177,
        255,
        110,
        76,
        49,
        192,
        38
      ],
      "accounts": [
        {
          "name": "resolver",
          "signer": true,
          "relations": [
            "contest"
          ]
        },
        {
          "name": "contest",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  116,
                  101,
                  115,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "contest.creator",
                "account": "contest"
              },
              {
                "kind": "account",
                "path": "contest.nonce",
                "account": "contest"
              }
            ]
          }
        }
      ],
      "args": [
        {
          "name": "yes",
          "type": "u32"
        },
        {
          "name": "void",
          "type": "u32"
        }
      ]
    },
    {
      "name": "scoreEntry",
      "discriminator": [
        231,
        190,
        137,
        114,
        174,
        90,
        253,
        147
      ],
      "accounts": [
        {
          "name": "contest",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  116,
                  101,
                  115,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "contest.creator",
                "account": "contest"
              },
              {
                "kind": "account",
                "path": "contest.nonce",
                "account": "contest"
              }
            ]
          },
          "relations": [
            "entry"
          ]
        },
        {
          "name": "entry",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  101,
                  110,
                  116,
                  114,
                  121
                ]
              },
              {
                "kind": "account",
                "path": "contest"
              },
              {
                "kind": "account",
                "path": "entry.leader",
                "account": "entry"
              }
            ]
          }
        }
      ],
      "args": []
    },
    {
      "name": "sponsorContest",
      "discriminator": [
        145,
        151,
        62,
        150,
        22,
        139,
        199,
        181
      ],
      "accounts": [
        {
          "name": "creator",
          "signer": true,
          "relations": [
            "contest"
          ]
        },
        {
          "name": "config",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  102,
                  105,
                  103
                ]
              }
            ]
          }
        },
        {
          "name": "contest",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  116,
                  101,
                  115,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "contest.creator",
                "account": "contest"
              },
              {
                "kind": "account",
                "path": "contest.nonce",
                "account": "contest"
              }
            ]
          }
        },
        {
          "name": "creatorToken",
          "writable": true
        },
        {
          "name": "vault",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  118,
                  97,
                  117,
                  108,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "contest"
              }
            ]
          }
        },
        {
          "name": "mint"
        },
        {
          "name": "tokenProgram"
        }
      ],
      "args": [
        {
          "name": "amount",
          "type": "u64"
        }
      ]
    },
    {
      "name": "stake",
      "discriminator": [
        206,
        176,
        202,
        18,
        200,
        209,
        179,
        108
      ],
      "accounts": [
        {
          "name": "payer",
          "writable": true,
          "signer": true
        },
        {
          "name": "owner",
          "signer": true
        },
        {
          "name": "config",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  102,
                  105,
                  103
                ]
              }
            ]
          }
        },
        {
          "name": "pool",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  112,
                  111,
                  111,
                  108
                ]
              },
              {
                "kind": "account",
                "path": "pool.creator",
                "account": "pool"
              },
              {
                "kind": "account",
                "path": "pool.nonce",
                "account": "pool"
              }
            ]
          }
        },
        {
          "name": "position",
          "writable": true
        },
        {
          "name": "ownerToken",
          "writable": true
        },
        {
          "name": "vault",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  118,
                  97,
                  117,
                  108,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              }
            ]
          }
        },
        {
          "name": "mint"
        },
        {
          "name": "tokenProgram"
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": [
        {
          "name": "side",
          "type": "u8"
        },
        {
          "name": "amount",
          "type": "u64"
        }
      ]
    },
    {
      "name": "sweep",
      "discriminator": [
        40,
        23,
        234,
        175,
        14,
        61,
        154,
        177
      ],
      "accounts": [
        {
          "name": "payer",
          "writable": true,
          "signer": true
        },
        {
          "name": "config",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  102,
                  105,
                  103
                ]
              }
            ]
          }
        },
        {
          "name": "pool",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  112,
                  111,
                  111,
                  108
                ]
              },
              {
                "kind": "account",
                "path": "pool.creator",
                "account": "pool"
              },
              {
                "kind": "account",
                "path": "pool.nonce",
                "account": "pool"
              }
            ]
          }
        },
        {
          "name": "vault",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  118,
                  97,
                  117,
                  108,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "pool"
              }
            ]
          }
        },
        {
          "name": "treasury"
        },
        {
          "name": "treasuryToken",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "account",
                "path": "treasury"
              },
              {
                "kind": "account",
                "path": "tokenProgram"
              },
              {
                "kind": "account",
                "path": "mint"
              }
            ],
            "program": {
              "kind": "const",
              "value": [
                140,
                151,
                37,
                143,
                78,
                36,
                137,
                241,
                187,
                61,
                16,
                41,
                20,
                142,
                13,
                131,
                11,
                90,
                19,
                153,
                218,
                255,
                16,
                132,
                4,
                142,
                123,
                216,
                219,
                233,
                248,
                89
              ]
            }
          }
        },
        {
          "name": "mint"
        },
        {
          "name": "tokenProgram"
        },
        {
          "name": "associatedTokenProgram",
          "address": "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL"
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": []
    },
    {
      "name": "sweepContest",
      "discriminator": [
        151,
        17,
        226,
        189,
        27,
        180,
        58,
        107
      ],
      "accounts": [
        {
          "name": "payer",
          "writable": true,
          "signer": true
        },
        {
          "name": "config",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  102,
                  105,
                  103
                ]
              }
            ]
          }
        },
        {
          "name": "contest",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  116,
                  101,
                  115,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "contest.creator",
                "account": "contest"
              },
              {
                "kind": "account",
                "path": "contest.nonce",
                "account": "contest"
              }
            ]
          }
        },
        {
          "name": "vault",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  118,
                  97,
                  117,
                  108,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "contest"
              }
            ]
          }
        },
        {
          "name": "creator"
        },
        {
          "name": "creatorToken",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "account",
                "path": "creator"
              },
              {
                "kind": "account",
                "path": "tokenProgram"
              },
              {
                "kind": "account",
                "path": "mint"
              }
            ],
            "program": {
              "kind": "const",
              "value": [
                140,
                151,
                37,
                143,
                78,
                36,
                137,
                241,
                187,
                61,
                16,
                41,
                20,
                142,
                13,
                131,
                11,
                90,
                19,
                153,
                218,
                255,
                16,
                132,
                4,
                142,
                123,
                216,
                219,
                233,
                248,
                89
              ]
            }
          }
        },
        {
          "name": "treasury"
        },
        {
          "name": "treasuryToken",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "account",
                "path": "treasury"
              },
              {
                "kind": "account",
                "path": "tokenProgram"
              },
              {
                "kind": "account",
                "path": "mint"
              }
            ],
            "program": {
              "kind": "const",
              "value": [
                140,
                151,
                37,
                143,
                78,
                36,
                137,
                241,
                187,
                61,
                16,
                41,
                20,
                142,
                13,
                131,
                11,
                90,
                19,
                153,
                218,
                255,
                16,
                132,
                4,
                142,
                123,
                216,
                219,
                233,
                248,
                89
              ]
            }
          }
        },
        {
          "name": "mint"
        },
        {
          "name": "tokenProgram"
        },
        {
          "name": "associatedTokenProgram",
          "address": "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL"
        },
        {
          "name": "systemProgram",
          "address": "11111111111111111111111111111111"
        }
      ],
      "args": []
    },
    {
      "name": "updateConfig",
      "discriminator": [
        29,
        158,
        252,
        191,
        10,
        83,
        219,
        99
      ],
      "accounts": [
        {
          "name": "admin",
          "signer": true,
          "relations": [
            "config"
          ]
        },
        {
          "name": "config",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  102,
                  105,
                  103
                ]
              }
            ]
          }
        }
      ],
      "args": [
        {
          "name": "arbiter",
          "type": "pubkey"
        },
        {
          "name": "treasury",
          "type": "pubkey"
        },
        {
          "name": "paused",
          "type": "bool"
        }
      ]
    }
  ],
  "accounts": [
    {
      "name": "config",
      "discriminator": [
        155,
        12,
        170,
        224,
        30,
        250,
        204,
        130
      ]
    },
    {
      "name": "contest",
      "discriminator": [
        216,
        26,
        88,
        18,
        251,
        80,
        201,
        96
      ]
    },
    {
      "name": "entry",
      "discriminator": [
        63,
        18,
        152,
        113,
        215,
        246,
        221,
        250
      ]
    },
    {
      "name": "pool",
      "discriminator": [
        241,
        154,
        109,
        4,
        17,
        177,
        109,
        188
      ]
    },
    {
      "name": "position",
      "discriminator": [
        170,
        188,
        143,
        228,
        122,
        64,
        247,
        208
      ]
    }
  ],
  "events": [
    {
      "name": "claimed",
      "discriminator": [
        217,
        192,
        123,
        72,
        108,
        150,
        248,
        33
      ]
    },
    {
      "name": "contestCreated",
      "discriminator": [
        132,
        15,
        183,
        141,
        44,
        207,
        42,
        86
      ]
    },
    {
      "name": "contestFinalized",
      "discriminator": [
        143,
        138,
        113,
        4,
        62,
        38,
        100,
        78
      ]
    },
    {
      "name": "contestScored",
      "discriminator": [
        23,
        96,
        152,
        227,
        143,
        112,
        137,
        234
      ]
    },
    {
      "name": "entryLocked",
      "discriminator": [
        146,
        222,
        194,
        23,
        61,
        136,
        29,
        150
      ]
    },
    {
      "name": "memberPaid",
      "discriminator": [
        179,
        79,
        62,
        187,
        28,
        198,
        229,
        102
      ]
    },
    {
      "name": "objected",
      "discriminator": [
        232,
        213,
        159,
        48,
        99,
        225,
        227,
        74
      ]
    },
    {
      "name": "outcomeProposed",
      "discriminator": [
        100,
        79,
        89,
        60,
        234,
        81,
        68,
        43
      ]
    },
    {
      "name": "poolCreated",
      "discriminator": [
        202,
        44,
        41,
        88,
        104,
        220,
        157,
        82
      ]
    },
    {
      "name": "poolFinalized",
      "discriminator": [
        11,
        108,
        200,
        20,
        59,
        220,
        39,
        186
      ]
    },
    {
      "name": "staked",
      "discriminator": [
        11,
        146,
        45,
        205,
        230,
        58,
        213,
        240
      ]
    },
    {
      "name": "swept",
      "discriminator": [
        254,
        138,
        9,
        198,
        192,
        61,
        165,
        135
      ]
    }
  ],
  "errors": [
    {
      "code": 6000,
      "name": "paused",
      "msg": "The protocol is paused"
    },
    {
      "code": 6001,
      "name": "notAdmin",
      "msg": "Only the config admin can do this"
    },
    {
      "code": 6002,
      "name": "notArbiter",
      "msg": "Only the arbiter can do this"
    },
    {
      "code": 6003,
      "name": "notResolver",
      "msg": "Only the resolver can do this"
    },
    {
      "code": 6004,
      "name": "notCreator",
      "msg": "Only the creator can do this"
    },
    {
      "code": 6005,
      "name": "wrongMint",
      "msg": "Wrong stake mint"
    },
    {
      "code": 6006,
      "name": "badQuestion",
      "msg": "Question is empty or too long"
    },
    {
      "code": 6007,
      "name": "closeInPast",
      "msg": "Close time must be in the future"
    },
    {
      "code": 6008,
      "name": "feeTooHigh",
      "msg": "Fee is above the cap"
    },
    {
      "code": 6009,
      "name": "badShare",
      "msg": "Share must be at most 10000 bps"
    },
    {
      "code": 6010,
      "name": "badStakeLimits",
      "msg": "Stake limits are invalid"
    },
    {
      "code": 6011,
      "name": "badWindow",
      "msg": "Objection or resolve window is out of range"
    },
    {
      "code": 6012,
      "name": "badSide",
      "msg": "Side must be Yes or No"
    },
    {
      "code": 6013,
      "name": "badOutcome",
      "msg": "Outcome must be Yes, No or Void"
    },
    {
      "code": 6014,
      "name": "stakeOutOfRange",
      "msg": "Stake is below the minimum or above the maximum per entry"
    },
    {
      "code": 6015,
      "name": "entriesClosed",
      "msg": "Entries are closed"
    },
    {
      "code": 6016,
      "name": "stillOpen",
      "msg": "Entries are still open"
    },
    {
      "code": 6017,
      "name": "wrongState",
      "msg": "Wrong state for this action"
    },
    {
      "code": 6018,
      "name": "objectionWindowOver",
      "msg": "The objection window has passed"
    },
    {
      "code": 6019,
      "name": "objectionWindowRunning",
      "msg": "The objection window is still running"
    },
    {
      "code": 6020,
      "name": "notParticipant",
      "msg": "Only a participant can object"
    },
    {
      "code": 6021,
      "name": "alreadyClaimed",
      "msg": "Already claimed"
    },
    {
      "code": 6022,
      "name": "sweepNotReady",
      "msg": "Nothing can be swept yet"
    },
    {
      "code": 6023,
      "name": "feesNotCollected",
      "msg": "Fees must be collected first"
    },
    {
      "code": 6024,
      "name": "wrongOwner",
      "msg": "Wrong owner account"
    },
    {
      "code": 6025,
      "name": "wrongRentReceiver",
      "msg": "Wrong rent receiver"
    },
    {
      "code": 6026,
      "name": "wrongTreasury",
      "msg": "Wrong treasury account"
    },
    {
      "code": 6027,
      "name": "overflow",
      "msg": "Arithmetic overflow"
    },
    {
      "code": 6028,
      "name": "badQuestionCount",
      "msg": "Contest needs 2 to 32 legs"
    },
    {
      "code": 6029,
      "name": "badTeam",
      "msg": "Team must have 1 to 5 distinct members"
    },
    {
      "code": 6030,
      "name": "badShares",
      "msg": "Team shares must add up to the entry fee"
    },
    {
      "code": 6031,
      "name": "badAnswers",
      "msg": "Answers use bits beyond the question count"
    },
    {
      "code": 6032,
      "name": "notMember",
      "msg": "Not a member of this entry"
    },
    {
      "code": 6033,
      "name": "alreadyFunded",
      "msg": "Already funded"
    },
    {
      "code": 6034,
      "name": "scoringIncomplete",
      "msg": "All locked entries must be scored first"
    },
    {
      "code": 6035,
      "name": "alreadyScored",
      "msg": "Entry already scored"
    },
    {
      "code": 6036,
      "name": "notLocked",
      "msg": "Entry is not locked"
    },
    {
      "code": 6037,
      "name": "notSponsor",
      "msg": "Only the creator can sponsor"
    },
    {
      "code": 6038,
      "name": "badLegsHash",
      "msg": "Legs hash must be set"
    }
  ],
  "types": [
    {
      "name": "claimed",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "pool",
            "type": "pubkey"
          },
          {
            "name": "owner",
            "type": "pubkey"
          },
          {
            "name": "side",
            "type": {
              "defined": {
                "name": "side"
              }
            }
          },
          {
            "name": "stake",
            "type": "u64"
          },
          {
            "name": "gross",
            "type": "u64"
          }
        ]
      }
    },
    {
      "name": "config",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "admin",
            "type": "pubkey"
          },
          {
            "name": "arbiter",
            "type": "pubkey"
          },
          {
            "name": "treasury",
            "docs": [
              "Wallet that owns the treasury token account (fees and rounding)."
            ],
            "type": "pubkey"
          },
          {
            "name": "mint",
            "docs": [
              "The only accepted stake mint (test USDC on devnet)."
            ],
            "type": "pubkey"
          },
          {
            "name": "paused",
            "type": "bool"
          },
          {
            "name": "poolsCreated",
            "type": "u64"
          },
          {
            "name": "contestsCreated",
            "type": "u64"
          },
          {
            "name": "bump",
            "type": "u8"
          }
        ]
      }
    },
    {
      "name": "contest",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "creator",
            "type": "pubkey"
          },
          {
            "name": "resolver",
            "type": "pubkey"
          },
          {
            "name": "nonce",
            "type": "u64"
          },
          {
            "name": "title",
            "type": "string"
          },
          {
            "name": "legsHash",
            "docs": [
              "SHA-256 of the canonical leg list (text lives off-chain). Commits the",
              "legs so they cannot change after anyone stakes."
            ],
            "type": {
              "array": [
                "u8",
                32
              ]
            }
          },
          {
            "name": "nQuestions",
            "type": "u8"
          },
          {
            "name": "groupId",
            "type": {
              "array": [
                "u8",
                16
              ]
            }
          },
          {
            "name": "entryFee",
            "type": "u64"
          },
          {
            "name": "sponsorTotal",
            "type": "u64"
          },
          {
            "name": "feeBps",
            "type": "u16"
          },
          {
            "name": "creatorShareBps",
            "type": "u16"
          },
          {
            "name": "minEntries",
            "type": "u16"
          },
          {
            "name": "maxTeam",
            "type": "u8"
          },
          {
            "name": "perfectOnly",
            "docs": [
              "Parlay rule: only entries correct on every non-void leg win; if none",
              "is, every stake is refunded. Otherwise the best score wins."
            ],
            "type": "bool"
          },
          {
            "name": "createdAt",
            "type": "i64"
          },
          {
            "name": "closeAt",
            "type": "i64"
          },
          {
            "name": "objectionSecs",
            "type": "u32"
          },
          {
            "name": "resolveBy",
            "type": "i64"
          },
          {
            "name": "status",
            "type": {
              "defined": {
                "name": "status"
              }
            }
          },
          {
            "name": "proposedYes",
            "type": "u32"
          },
          {
            "name": "proposedVoid",
            "type": "u32"
          },
          {
            "name": "proposedAt",
            "type": "i64"
          },
          {
            "name": "resultsYes",
            "type": "u32"
          },
          {
            "name": "resultsVoid",
            "type": "u32"
          },
          {
            "name": "cancelled",
            "type": "bool"
          },
          {
            "name": "noWinner",
            "docs": [
              "Set with `cancelled` when a perfect-only contest has no perfect entry."
            ],
            "type": "bool"
          },
          {
            "name": "finalizedAt",
            "type": "i64"
          },
          {
            "name": "entriesCreated",
            "type": "u32"
          },
          {
            "name": "lockedEntries",
            "type": "u32"
          },
          {
            "name": "scoredEntries",
            "type": "u32"
          },
          {
            "name": "maxScore",
            "type": "u8"
          },
          {
            "name": "winners",
            "type": "u32"
          },
          {
            "name": "entryPot",
            "type": "u64"
          },
          {
            "name": "fee",
            "type": "u64"
          },
          {
            "name": "creatorFee",
            "type": "u64"
          },
          {
            "name": "feesCollected",
            "type": "bool"
          },
          {
            "name": "sponsorRefunded",
            "type": "bool"
          },
          {
            "name": "membersToClaim",
            "type": "u32"
          },
          {
            "name": "membersClaimed",
            "type": "u32"
          },
          {
            "name": "paidOut",
            "type": "u64"
          },
          {
            "name": "swept",
            "type": "bool"
          },
          {
            "name": "bump",
            "type": "u8"
          },
          {
            "name": "vaultBump",
            "type": "u8"
          }
        ]
      }
    },
    {
      "name": "contestCreated",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "contest",
            "type": "pubkey"
          },
          {
            "name": "creator",
            "type": "pubkey"
          },
          {
            "name": "entryFee",
            "type": "u64"
          },
          {
            "name": "closeAt",
            "type": "i64"
          },
          {
            "name": "nQuestions",
            "type": "u8"
          },
          {
            "name": "perfectOnly",
            "type": "bool"
          }
        ]
      }
    },
    {
      "name": "contestFinalized",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "contest",
            "type": "pubkey"
          },
          {
            "name": "resultsYes",
            "type": "u32"
          },
          {
            "name": "resultsVoid",
            "type": "u32"
          },
          {
            "name": "cancelled",
            "type": "bool"
          }
        ]
      }
    },
    {
      "name": "contestScored",
      "docs": [
        "Emitted when the last locked entry is scored. `no_winner` means a",
        "perfect-only contest had no perfect entry and refunds everyone."
      ],
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "contest",
            "type": "pubkey"
          },
          {
            "name": "maxScore",
            "type": "u8"
          },
          {
            "name": "winners",
            "type": "u32"
          },
          {
            "name": "noWinner",
            "type": "bool"
          }
        ]
      }
    },
    {
      "name": "createContestArgs",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "nonce",
            "type": "u64"
          },
          {
            "name": "title",
            "type": "string"
          },
          {
            "name": "legsHash",
            "docs": [
              "SHA-256 of the canonical leg list; the text is stored off-chain."
            ],
            "type": {
              "array": [
                "u8",
                32
              ]
            }
          },
          {
            "name": "nQuestions",
            "type": "u8"
          },
          {
            "name": "groupId",
            "type": {
              "array": [
                "u8",
                16
              ]
            }
          },
          {
            "name": "entryFee",
            "type": "u64"
          },
          {
            "name": "feeBps",
            "type": "u16"
          },
          {
            "name": "creatorShareBps",
            "type": "u16"
          },
          {
            "name": "minEntries",
            "type": "u16"
          },
          {
            "name": "maxTeam",
            "type": "u8"
          },
          {
            "name": "perfectOnly",
            "docs": [
              "Parlay rule: pay only entries correct on every non-void leg, refund if none."
            ],
            "type": "bool"
          },
          {
            "name": "closeAt",
            "type": "i64"
          },
          {
            "name": "objectionSecs",
            "type": "u32"
          },
          {
            "name": "resolveWindowSecs",
            "type": "u32"
          },
          {
            "name": "resolver",
            "type": "pubkey"
          }
        ]
      }
    },
    {
      "name": "createPoolArgs",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "nonce",
            "type": "u64"
          },
          {
            "name": "kind",
            "type": {
              "defined": {
                "name": "poolKind"
              }
            }
          },
          {
            "name": "question",
            "type": "string"
          },
          {
            "name": "groupId",
            "type": {
              "array": [
                "u8",
                16
              ]
            }
          },
          {
            "name": "matchId",
            "type": "u64"
          },
          {
            "name": "closeAt",
            "type": "i64"
          },
          {
            "name": "objectionSecs",
            "type": "u32"
          },
          {
            "name": "resolveWindowSecs",
            "type": "u32"
          },
          {
            "name": "feeBps",
            "type": "u16"
          },
          {
            "name": "creatorShareBps",
            "type": "u16"
          },
          {
            "name": "minStake",
            "type": "u64"
          },
          {
            "name": "maxStake",
            "type": "u64"
          },
          {
            "name": "minPeoplePerSide",
            "type": "u16"
          },
          {
            "name": "resolver",
            "type": "pubkey"
          }
        ]
      }
    },
    {
      "name": "entry",
      "docs": [
        "A team (or solo) entry. Members fund their own share; the entry locks only",
        "when every member has funded before close. Funding is each member's consent",
        "to the answers, which are fixed when the entry is created."
      ],
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "contest",
            "type": "pubkey"
          },
          {
            "name": "leader",
            "type": "pubkey"
          },
          {
            "name": "label",
            "type": "string"
          },
          {
            "name": "answersYes",
            "type": "u32"
          },
          {
            "name": "nMembers",
            "type": "u8"
          },
          {
            "name": "members",
            "type": {
              "array": [
                "pubkey",
                5
              ]
            }
          },
          {
            "name": "shares",
            "type": {
              "array": [
                "u64",
                5
              ]
            }
          },
          {
            "name": "fundedMask",
            "type": "u8"
          },
          {
            "name": "claimedMask",
            "type": "u8"
          },
          {
            "name": "locked",
            "type": "bool"
          },
          {
            "name": "lockSeq",
            "type": "u32"
          },
          {
            "name": "scored",
            "type": "bool"
          },
          {
            "name": "score",
            "type": "u8"
          },
          {
            "name": "bump",
            "type": "u8"
          }
        ]
      }
    },
    {
      "name": "entryLocked",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "contest",
            "type": "pubkey"
          },
          {
            "name": "entry",
            "type": "pubkey"
          },
          {
            "name": "lockSeq",
            "type": "u32"
          }
        ]
      }
    },
    {
      "name": "memberPaid",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "contest",
            "type": "pubkey"
          },
          {
            "name": "entry",
            "type": "pubkey"
          },
          {
            "name": "member",
            "type": "pubkey"
          },
          {
            "name": "gross",
            "type": "u64"
          }
        ]
      }
    },
    {
      "name": "objected",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "pool",
            "type": "pubkey"
          },
          {
            "name": "by",
            "type": "pubkey"
          }
        ]
      }
    },
    {
      "name": "outcome",
      "type": {
        "kind": "enum",
        "variants": [
          {
            "name": "pending"
          },
          {
            "name": "yes"
          },
          {
            "name": "no"
          },
          {
            "name": "void"
          }
        ]
      }
    },
    {
      "name": "outcomeProposed",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "pool",
            "type": "pubkey"
          },
          {
            "name": "outcome",
            "type": {
              "defined": {
                "name": "outcome"
              }
            }
          },
          {
            "name": "objectionEnds",
            "type": "i64"
          }
        ]
      }
    },
    {
      "name": "pool",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "creator",
            "type": "pubkey"
          },
          {
            "name": "resolver",
            "type": "pubkey"
          },
          {
            "name": "nonce",
            "type": "u64"
          },
          {
            "name": "kind",
            "type": {
              "defined": {
                "name": "poolKind"
              }
            }
          },
          {
            "name": "question",
            "type": "string"
          },
          {
            "name": "groupId",
            "docs": [
              "Off-chain group this pool belongs to (all zero = public)."
            ],
            "type": {
              "array": [
                "u8",
                16
              ]
            }
          },
          {
            "name": "matchId",
            "docs": [
              "External match reference (0 = none)."
            ],
            "type": "u64"
          },
          {
            "name": "createdAt",
            "type": "i64"
          },
          {
            "name": "closeAt",
            "type": "i64"
          },
          {
            "name": "objectionSecs",
            "type": "u32"
          },
          {
            "name": "resolveBy",
            "docs": [
              "After this time, an Open pool with no proposal can be voided by anyone."
            ],
            "type": "i64"
          },
          {
            "name": "feeBps",
            "type": "u16"
          },
          {
            "name": "creatorShareBps",
            "type": "u16"
          },
          {
            "name": "minStake",
            "type": "u64"
          },
          {
            "name": "maxStake",
            "type": "u64"
          },
          {
            "name": "minPeoplePerSide",
            "type": "u16"
          },
          {
            "name": "yesTotal",
            "type": "u64"
          },
          {
            "name": "noTotal",
            "type": "u64"
          },
          {
            "name": "yesPeople",
            "type": "u32"
          },
          {
            "name": "noPeople",
            "type": "u32"
          },
          {
            "name": "status",
            "type": {
              "defined": {
                "name": "status"
              }
            }
          },
          {
            "name": "proposed",
            "type": {
              "defined": {
                "name": "outcome"
              }
            }
          },
          {
            "name": "proposedAt",
            "type": "i64"
          },
          {
            "name": "outcome",
            "type": {
              "defined": {
                "name": "outcome"
              }
            }
          },
          {
            "name": "settlement",
            "type": {
              "defined": {
                "name": "settlement"
              }
            }
          },
          {
            "name": "finalizedAt",
            "type": "i64"
          },
          {
            "name": "fee",
            "type": "u64"
          },
          {
            "name": "creatorFee",
            "type": "u64"
          },
          {
            "name": "feesCollected",
            "type": "bool"
          },
          {
            "name": "claimedPeople",
            "type": "u32"
          },
          {
            "name": "winnersClaimed",
            "type": "u32"
          },
          {
            "name": "paidOut",
            "type": "u64"
          },
          {
            "name": "swept",
            "type": "bool"
          },
          {
            "name": "bump",
            "type": "u8"
          },
          {
            "name": "vaultBump",
            "type": "u8"
          }
        ]
      }
    },
    {
      "name": "poolCreated",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "pool",
            "type": "pubkey"
          },
          {
            "name": "creator",
            "type": "pubkey"
          },
          {
            "name": "resolver",
            "type": "pubkey"
          },
          {
            "name": "kind",
            "type": {
              "defined": {
                "name": "poolKind"
              }
            }
          },
          {
            "name": "closeAt",
            "type": "i64"
          },
          {
            "name": "groupId",
            "type": {
              "array": [
                "u8",
                16
              ]
            }
          }
        ]
      }
    },
    {
      "name": "poolFinalized",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "pool",
            "type": "pubkey"
          },
          {
            "name": "outcome",
            "type": {
              "defined": {
                "name": "outcome"
              }
            }
          },
          {
            "name": "settlement",
            "type": {
              "defined": {
                "name": "settlement"
              }
            }
          },
          {
            "name": "fee",
            "type": "u64"
          }
        ]
      }
    },
    {
      "name": "poolKind",
      "type": {
        "kind": "enum",
        "variants": [
          {
            "name": "standard"
          },
          {
            "name": "live"
          }
        ]
      }
    },
    {
      "name": "position",
      "docs": [
        "One owner's aggregated stake on one side of one pool."
      ],
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "pool",
            "type": "pubkey"
          },
          {
            "name": "owner",
            "type": "pubkey"
          },
          {
            "name": "side",
            "type": {
              "defined": {
                "name": "side"
              }
            }
          },
          {
            "name": "stake",
            "type": "u64"
          },
          {
            "name": "entries",
            "type": "u16"
          },
          {
            "name": "rentPayer",
            "docs": [
              "Who paid the account rent; refunded when the position closes on claim."
            ],
            "type": "pubkey"
          },
          {
            "name": "bump",
            "type": "u8"
          }
        ]
      }
    },
    {
      "name": "settlement",
      "type": {
        "kind": "enum",
        "variants": [
          {
            "name": "pending"
          },
          {
            "name": "settled"
          },
          {
            "name": "refundVoid"
          },
          {
            "name": "refundOneSided"
          },
          {
            "name": "refundMinimumNotMet"
          }
        ]
      }
    },
    {
      "name": "side",
      "type": {
        "kind": "enum",
        "variants": [
          {
            "name": "yes"
          },
          {
            "name": "no"
          }
        ]
      }
    },
    {
      "name": "staked",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "pool",
            "type": "pubkey"
          },
          {
            "name": "owner",
            "type": "pubkey"
          },
          {
            "name": "side",
            "type": {
              "defined": {
                "name": "side"
              }
            }
          },
          {
            "name": "amount",
            "type": "u64"
          },
          {
            "name": "yesTotal",
            "type": "u64"
          },
          {
            "name": "noTotal",
            "type": "u64"
          }
        ]
      }
    },
    {
      "name": "status",
      "type": {
        "kind": "enum",
        "variants": [
          {
            "name": "open"
          },
          {
            "name": "proposed"
          },
          {
            "name": "disputed"
          },
          {
            "name": "final"
          }
        ]
      }
    },
    {
      "name": "swept",
      "type": {
        "kind": "struct",
        "fields": [
          {
            "name": "account",
            "type": "pubkey"
          },
          {
            "name": "amount",
            "type": "u64"
          }
        ]
      }
    }
  ],
  "constants": [
    {
      "name": "configSeed",
      "type": "bytes",
      "value": "[99, 111, 110, 102, 105, 103]"
    },
    {
      "name": "contestSeed",
      "type": "bytes",
      "value": "[99, 111, 110, 116, 101, 115, 116]"
    },
    {
      "name": "entrySeed",
      "type": "bytes",
      "value": "[101, 110, 116, 114, 121]"
    },
    {
      "name": "poolSeed",
      "type": "bytes",
      "value": "[112, 111, 111, 108]"
    },
    {
      "name": "positionSeed",
      "type": "bytes",
      "value": "[112, 111, 115, 105, 116, 105, 111, 110]"
    },
    {
      "name": "vaultSeed",
      "type": "bytes",
      "value": "[118, 97, 117, 108, 116]"
    }
  ]
};
