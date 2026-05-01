#include "llvm/IR/Function.h"
#include "llvm/IR/GlobalAlias.h"
#include "llvm/IR/GlobalVariable.h"
#include "llvm/IR/Module.h"
#include "llvm/Passes/PassBuilder.h"
#include "llvm/Passes/PassPlugin.h"

#include <random>
#include <string>

using namespace llvm;

static std::string generatePrefix() {
  std::random_device rd;
  std::mt19937 gen(rd());
  std::uniform_int_distribution<> dis(0, 35);

  const char chars[] = "abcdefghijklmnopqrstuvwxyz0123456789";
  std::string prefix = "__live_patching_";
  for (int i = 0; i < 8; i++)
    prefix += chars[dis(gen)];
  prefix += "_";
  return prefix;
}

// Generated once per plugin load, shared across all module runs
static const std::string Prefix = generatePrefix();
struct PrefixSymbolsPass : public PassInfoMixin<PrefixSymbolsPass> {
  PreservedAnalyses run(Module &M, ModuleAnalysisManager &) {
    for (Function &F : M) {
      if (!F.getName().starts_with("llvm.") && !F.isDeclaration()) {
        F.setName(Prefix + F.getName());
      }
    }

    for (GlobalVariable &GV : M.globals()) {
      if (GV.hasName() && !GV.getName().starts_with("llvm.") &&
          !GV.isDeclaration()) {
        GV.setName(Prefix + GV.getName());
      }
    }

    for (GlobalAlias &GA : M.aliases()) {
      if (!GA.isDeclaration()) {
        GA.setName(Prefix + GA.getName());
      }
    }

    return PreservedAnalyses::all();
  }
};

extern "C" ::llvm::PassPluginLibraryInfo LLVM_ATTRIBUTE_WEAK
llvmGetPassPluginInfo() {
  return {LLVM_PLUGIN_API_VERSION, "PrefixSymbols", LLVM_VERSION_STRING,
          [](PassBuilder &PB) {
            PB.registerPipelineParsingCallback(
                [](StringRef Name, ModulePassManager &MPM,
                   ArrayRef<PassBuilder::PipelineElement>) {
                  if (Name == "prefix-symbols") {
                    MPM.addPass(PrefixSymbolsPass());
                    return true;
                  }
                  return false;
                });
          }};
}
