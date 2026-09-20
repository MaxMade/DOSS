; ModuleID = 'parameter_on_stack/test.c'
source_filename = "parameter_on_stack/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @add(i32 noundef %0, i32 noundef %1, i32 noundef %2, i32 noundef %3, i32 noundef %4, i32 noundef %5, i32 noundef %6, i32 noundef %7) #0 !dbg !10 {
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  %11 = alloca i32, align 4
  %12 = alloca i32, align 4
  %13 = alloca i32, align 4
  %14 = alloca i32, align 4
  %15 = alloca i32, align 4
  %16 = alloca i32, align 4
  store i32 %0, ptr %9, align 4
  call void @llvm.dbg.declare(metadata ptr %9, metadata !15, metadata !DIExpression()), !dbg !16
  store i32 %1, ptr %10, align 4
  call void @llvm.dbg.declare(metadata ptr %10, metadata !17, metadata !DIExpression()), !dbg !18
  store i32 %2, ptr %11, align 4
  call void @llvm.dbg.declare(metadata ptr %11, metadata !19, metadata !DIExpression()), !dbg !20
  store i32 %3, ptr %12, align 4
  call void @llvm.dbg.declare(metadata ptr %12, metadata !21, metadata !DIExpression()), !dbg !22
  store i32 %4, ptr %13, align 4
  call void @llvm.dbg.declare(metadata ptr %13, metadata !23, metadata !DIExpression()), !dbg !24
  store i32 %5, ptr %14, align 4
  call void @llvm.dbg.declare(metadata ptr %14, metadata !25, metadata !DIExpression()), !dbg !26
  store i32 %6, ptr %15, align 4
  call void @llvm.dbg.declare(metadata ptr %15, metadata !27, metadata !DIExpression()), !dbg !28
  store i32 %7, ptr %16, align 4
  call void @llvm.dbg.declare(metadata ptr %16, metadata !29, metadata !DIExpression()), !dbg !30
  %17 = load i32, ptr %9, align 4, !dbg !31
  %18 = load i32, ptr %10, align 4, !dbg !32
  %19 = add nsw i32 %17, %18, !dbg !33
  %20 = load i32, ptr %11, align 4, !dbg !34
  %21 = add nsw i32 %19, %20, !dbg !35
  %22 = load i32, ptr %12, align 4, !dbg !36
  %23 = add nsw i32 %21, %22, !dbg !37
  %24 = load i32, ptr %13, align 4, !dbg !38
  %25 = add nsw i32 %23, %24, !dbg !39
  %26 = load i32, ptr %14, align 4, !dbg !40
  %27 = add nsw i32 %25, %26, !dbg !41
  %28 = load i32, ptr %15, align 4, !dbg !42
  %29 = add nsw i32 %27, %28, !dbg !43
  %30 = load i32, ptr %16, align 4, !dbg !44
  %31 = add nsw i32 %29, %30, !dbg !45
  ret i32 %31, !dbg !46
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !47 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !53, metadata !DIExpression()), !dbg !54
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !55, metadata !DIExpression()), !dbg !56
  %6 = call i32 @add(i32 noundef 1, i32 noundef 2, i32 noundef 3, i32 noundef 4, i32 noundef 5, i32 noundef 6, i32 noundef 7, i32 noundef 8), !dbg !57
  ret i32 %6, !dbg !58
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!2, !3, !4, !5, !6, !7, !8}
!llvm.ident = !{!9}

!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, splitDebugInlining: false, nameTableKind: None)
!1 = !DIFile(filename: "parameter_on_stack/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "13b645316bbd7165d927ff3af641c3d2")
!2 = !{i32 7, !"Dwarf Version", i32 5}
!3 = !{i32 2, !"Debug Info Version", i32 3}
!4 = !{i32 1, !"wchar_size", i32 4}
!5 = !{i32 8, !"PIC Level", i32 2}
!6 = !{i32 7, !"PIE Level", i32 2}
!7 = !{i32 7, !"uwtable", i32 2}
!8 = !{i32 7, !"frame-pointer", i32 2}
!9 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!10 = distinct !DISubprogram(name: "add", scope: !1, file: !1, line: 1, type: !11, scopeLine: 1, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !14)
!11 = !DISubroutineType(types: !12)
!12 = !{!13, !13, !13, !13, !13, !13, !13, !13, !13}
!13 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!14 = !{}
!15 = !DILocalVariable(name: "i0", arg: 1, scope: !10, file: !1, line: 1, type: !13)
!16 = !DILocation(line: 1, column: 13, scope: !10)
!17 = !DILocalVariable(name: "i1", arg: 2, scope: !10, file: !1, line: 1, type: !13)
!18 = !DILocation(line: 1, column: 21, scope: !10)
!19 = !DILocalVariable(name: "i2", arg: 3, scope: !10, file: !1, line: 1, type: !13)
!20 = !DILocation(line: 1, column: 29, scope: !10)
!21 = !DILocalVariable(name: "i3", arg: 4, scope: !10, file: !1, line: 1, type: !13)
!22 = !DILocation(line: 1, column: 37, scope: !10)
!23 = !DILocalVariable(name: "i4", arg: 5, scope: !10, file: !1, line: 1, type: !13)
!24 = !DILocation(line: 1, column: 45, scope: !10)
!25 = !DILocalVariable(name: "i5", arg: 6, scope: !10, file: !1, line: 1, type: !13)
!26 = !DILocation(line: 1, column: 53, scope: !10)
!27 = !DILocalVariable(name: "i6", arg: 7, scope: !10, file: !1, line: 1, type: !13)
!28 = !DILocation(line: 1, column: 61, scope: !10)
!29 = !DILocalVariable(name: "i7", arg: 8, scope: !10, file: !1, line: 1, type: !13)
!30 = !DILocation(line: 1, column: 69, scope: !10)
!31 = !DILocation(line: 2, column: 10, scope: !10)
!32 = !DILocation(line: 2, column: 15, scope: !10)
!33 = !DILocation(line: 2, column: 13, scope: !10)
!34 = !DILocation(line: 2, column: 20, scope: !10)
!35 = !DILocation(line: 2, column: 18, scope: !10)
!36 = !DILocation(line: 2, column: 25, scope: !10)
!37 = !DILocation(line: 2, column: 23, scope: !10)
!38 = !DILocation(line: 2, column: 30, scope: !10)
!39 = !DILocation(line: 2, column: 28, scope: !10)
!40 = !DILocation(line: 2, column: 35, scope: !10)
!41 = !DILocation(line: 2, column: 33, scope: !10)
!42 = !DILocation(line: 2, column: 40, scope: !10)
!43 = !DILocation(line: 2, column: 38, scope: !10)
!44 = !DILocation(line: 2, column: 45, scope: !10)
!45 = !DILocation(line: 2, column: 43, scope: !10)
!46 = !DILocation(line: 2, column: 3, scope: !10)
!47 = distinct !DISubprogram(name: "main", scope: !1, file: !1, line: 4, type: !48, scopeLine: 4, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !14)
!48 = !DISubroutineType(types: !49)
!49 = !{!13, !13, !50}
!50 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !51, size: 64)
!51 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !52, size: 64)
!52 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!53 = !DILocalVariable(name: "argc", arg: 1, scope: !47, file: !1, line: 4, type: !13)
!54 = !DILocation(line: 4, column: 14, scope: !47)
!55 = !DILocalVariable(name: "argv", arg: 2, scope: !47, file: !1, line: 4, type: !50)
!56 = !DILocation(line: 4, column: 26, scope: !47)
!57 = !DILocation(line: 4, column: 43, scope: !47)
!58 = !DILocation(line: 4, column: 36, scope: !47)
