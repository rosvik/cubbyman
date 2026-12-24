# Changelog

## 0.1.0 (2026-12-24)


### ⚠ BREAKING CHANGES

* set default port number to 8600
* change api path

### Features

* add `cmd` config option ([1620bd8](https://github.com/rosvik/cubbyman/commit/1620bd8b55cc5a2ed596395955cfc69127cb16fa))
* add `print-config` command ([33bca82](https://github.com/rosvik/cubbyman/commit/33bca8238b4b5fbda7db338a2a925a8e34c834b3))
* add `user` config option ([8282ecb](https://github.com/rosvik/cubbyman/commit/8282ecbec59739698fe2c4fc45aa53b0839d6132))
* add basic auth to reload endpoint ([3eba3fa](https://github.com/rosvik/cubbyman/commit/3eba3fa5341d5d36a063367427822907e0bfd823))
* add bridge_ip config option ([170c4bc](https://github.com/rosvik/cubbyman/commit/170c4bc01703a1c3ce3463dd4c41927fd848b3a4))
* add initial info printout ([cc0a494](https://github.com/rosvik/cubbyman/commit/cc0a494ebb0cff242444dac17d4689addf25e8d5))
* add option to reload single container ([b74b3e3](https://github.com/rosvik/cubbyman/commit/b74b3e3061a8bfb381a406261b9f89be124031e4))
* add POC for listing, running and removing containers ([c737268](https://github.com/rosvik/cubbyman/commit/c73726857a32994e90ba3728d668b91631c2b530))
* add pull command ([824bcc4](https://github.com/rosvik/cubbyman/commit/824bcc4631437d4c8f42b049d766825d58b8e3c7))
* add purge option ([89b5f74](https://github.com/rosvik/cubbyman/commit/89b5f74975c0dbcd9bc28108b7074efbd2b8f30c))
* add registry login config ([2adf8fe](https://github.com/rosvik/cubbyman/commit/2adf8fe4c36d00ff7bf848d90e24ded0f4799c8a))
* add reload_all command ([51b268b](https://github.com/rosvik/cubbyman/commit/51b268bd835a40d3dcbfdd4547e11b6a517b4926))
* add support for mounts ([0ed8194](https://github.com/rosvik/cubbyman/commit/0ed819429759050638d270d7ff9f947f48b1e8c4))
* add support for volumes ([47f02f4](https://github.com/rosvik/cubbyman/commit/47f02f4ef62dfce1c269e649d89bd2390ed7d5d6))
* add unauthenticated serve command for reloading ([bf50c42](https://github.com/rosvik/cubbyman/commit/bf50c422b82e8a4d196fc76c751a8ec2f97fb124))
* implement config ([eca77b4](https://github.com/rosvik/cubbyman/commit/eca77b49a1234f921dfb0c0112224f6e1e57128c))
* improve and prettify status output ([b618fb3](https://github.com/rosvik/cubbyman/commit/b618fb3793fdad26e1459d42a6d8debda4b046af))
* improve error messages in case of invalid paths ([14186c9](https://github.com/rosvik/cubbyman/commit/14186c9fe0a374750f6fb99355c398b06088ddf2))
* improve logs during run_container ([7cc15ca](https://github.com/rosvik/cubbyman/commit/7cc15caeabd42a71861d324aa4b3ec9e06cb3eab))
* list only running containers ([c3e9c23](https://github.com/rosvik/cubbyman/commit/c3e9c231435654c2904d81cf5f938fefc73fdd68))
* log errors on create image ([2b191a1](https://github.com/rosvik/cubbyman/commit/2b191a165ae996e34a70a234d3e980262b31f4a1))
* make format_port output clickable ([7fd98a8](https://github.com/rosvik/cubbyman/commit/7fd98a8ebe3bf265ef8d009689a3af4274101eda))
* make registry credentials optional ([f6c8e67](https://github.com/rosvik/cubbyman/commit/f6c8e671b3c263bcab1195449ec739b82dbdbe9b))
* parse adjacent .env as secrets ([d90e1ba](https://github.com/rosvik/cubbyman/commit/d90e1ba19248cd25d00c456aace478cef56d53ae))
* recursively load included configs ([88399cb](https://github.com/rosvik/cubbyman/commit/88399cbf846b4c254475b473e4a720a856292d1b))
* reload config on every POST /reload ([e98b886](https://github.com/rosvik/cubbyman/commit/e98b886a93c28f80db8e71bd070c1c177c22bebd))
* remove .cubbyfile.toml fallback ([fbe44d6](https://github.com/rosvik/cubbyman/commit/fbe44d6534a510ed64620fd491c699741592b571))
* remove `pull` command ([4ff0a5f](https://github.com/rosvik/cubbyman/commit/4ff0a5f111f09c3f69d9522f20413c254b0f1c70))
* remove duplicate logins and prevent duplicate names ([5a977f4](https://github.com/rosvik/cubbyman/commit/5a977f4b2a75351eb6704f255174aa8847421d15))
* remove pre-existing containers when running new containers ([961894e](https://github.com/rosvik/cubbyman/commit/961894ee5148fe976886de9da2731386dd64bf0f))
* remove unnecessary error message when removing existing container ([87be099](https://github.com/rosvik/cubbyman/commit/87be099773ebe5d5f6ad74a331b1f9ddf840a4d8))
* rename default config to cubbyfile.toml ([65488c9](https://github.com/rosvik/cubbyman/commit/65488c90965340f2b5bb29ee838dbf3395738089))
* replace `remove-container` command with `destroy` ([b846110](https://github.com/rosvik/cubbyman/commit/b8461104fe8f718b744dce2b19c5244e88508265))
* replace network config with custom bridge networks ([0860cdd](https://github.com/rosvik/cubbyman/commit/0860cdd5a399dbf616bc6f3747e81428cc8cce60))
* resolve mount paths relative to config file ([e4af2fb](https://github.com/rosvik/cubbyman/commit/e4af2fb5174c4e0209b5da5759dd5484f98950be))
* set empty Vec's as default ([a0ab64d](https://github.com/rosvik/cubbyman/commit/a0ab64d95f6813670496a5057301251835dce732))
* specify exposed_ports when running containers ([f139382](https://github.com/rosvik/cubbyman/commit/f139382672fa4d133559cda94fa8947d8964d87e))
* support multiple containers per config file ([6621bf3](https://github.com/rosvik/cubbyman/commit/6621bf37ed0fc50cd48f0a33dc95a6a0aaecd43e))
* support relative host_path for mounts ([65853ff](https://github.com/rosvik/cubbyman/commit/65853ffa603904c15ddbf0b1068369e965706cdb))
* support single key secrets ([faac54a](https://github.com/rosvik/cubbyman/commit/faac54a4e616bfb8c30e1f2d0765e7a539de9d26))
* update list containers ([8f109f4](https://github.com/rosvik/cubbyman/commit/8f109f4dec1bee978ebe72e05e83e2b8a1a1d5b4))
* update print containers command ([916a9d5](https://github.com/rosvik/cubbyman/commit/916a9d5ff39a51cee3b24947293c3c70abb09fb3))
* update webhook endpoints ([e67c640](https://github.com/rosvik/cubbyman/commit/e67c6408e58ce7b79ad18dd35c3e840661d0914a))
* use clap to select command ([a4e4244](https://github.com/rosvik/cubbyman/commit/a4e424404fe3a22cad0c291482719551923ea5a2))
* use clio for input file parsing ([972a893](https://github.com/rosvik/cubbyman/commit/972a89346f41dfb78b189b7892f29c71117c1f2b))


### Bug Fixes

* cancel run container if it can't be created ([5e4a7f0](https://github.com/rosvik/cubbyman/commit/5e4a7f01ac73088fea1a7459669f4704de9ebe12))
* canonicalize absolute paths ([fac18b6](https://github.com/rosvik/cubbyman/commit/fac18b67f3b48ddfea66f1ade68c56d82d5f3ee4))
* handle containers with secrets but no other env ([adeb2ae](https://github.com/rosvik/cubbyman/commit/adeb2aecade3a1e4057945d2d34f78155694f872))
* make mounts absolute after they are relative ([45ea8a1](https://github.com/rosvik/cubbyman/commit/45ea8a17f8d4bd436340503a3e5f0ec98a4f7b6e))
* prevent quotes in `clio::input` to_path_buf conversion ([499d562](https://github.com/rosvik/cubbyman/commit/499d562e0f98f1cb3819f017bbf274b2d47586c3))
* update router auth layer ([24b88bd](https://github.com/rosvik/cubbyman/commit/24b88bd7b72fcb59842d802f48eac001750c019b))


### Reverts

* re-apply whitespace ([6756ae6](https://github.com/rosvik/cubbyman/commit/6756ae62298f1ba5ddf3851b3806c684a1dc5514))
* set default port number to 8600 ([748a24f](https://github.com/rosvik/cubbyman/commit/748a24ffe11c91ba9fec5d6a2af0a0cb27dd4300))


### Code Refactoring

* change api path ([7434fe0](https://github.com/rosvik/cubbyman/commit/7434fe082dd7bcdd2e397d8cbfb7356495d800fe))
