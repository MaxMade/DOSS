; ModuleID = 'main_bubble_sort/test.c'
source_filename = "main_bubble_sort/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@__const.main.a = private unnamed_addr constant [4 x i32] [i32 4, i32 3, i32 2, i32 1], align 16

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !10 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca [4 x i32], align 16
  %7 = alloca i64, align 8
  %8 = alloca i64, align 8
  %9 = alloca i64, align 8
  %10 = alloca i32, align 4
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !18, metadata !DIExpression()), !dbg !19
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !20, metadata !DIExpression()), !dbg !21
  call void @llvm.dbg.declare(metadata ptr %6, metadata !22, metadata !DIExpression()), !dbg !26
  call void @llvm.memcpy.p0.p0.i64(ptr align 16 %6, ptr align 16 @__const.main.a, i64 16, i1 false), !dbg !26
  call void @llvm.dbg.declare(metadata ptr %7, metadata !27, metadata !DIExpression()), !dbg !29
  store i64 4, ptr %7, align 8, !dbg !29
  call void @llvm.dbg.declare(metadata ptr %8, metadata !30, metadata !DIExpression()), !dbg !32
  store i64 0, ptr %8, align 8, !dbg !32
  br label %11, !dbg !33

11:                                               ; preds = %46, %2
  %12 = load i64, ptr %8, align 8, !dbg !34
  %13 = load i64, ptr %7, align 8, !dbg !36
  %14 = icmp slt i64 %12, %13, !dbg !37
  br i1 %14, label %15, label %49, !dbg !38

15:                                               ; preds = %11
  call void @llvm.dbg.declare(metadata ptr %9, metadata !39, metadata !DIExpression()), !dbg !42
  %16 = load i64, ptr %8, align 8, !dbg !43
  store i64 %16, ptr %9, align 8, !dbg !42
  br label %17, !dbg !44

17:                                               ; preds = %42, %15
  %18 = load i64, ptr %9, align 8, !dbg !45
  %19 = load i64, ptr %7, align 8, !dbg !47
  %20 = icmp slt i64 %18, %19, !dbg !48
  br i1 %20, label %21, label %45, !dbg !49

21:                                               ; preds = %17
  %22 = load i64, ptr %8, align 8, !dbg !50
  %23 = getelementptr inbounds [4 x i32], ptr %6, i64 0, i64 %22, !dbg !53
  %24 = load i32, ptr %23, align 4, !dbg !53
  %25 = load i64, ptr %9, align 8, !dbg !54
  %26 = getelementptr inbounds [4 x i32], ptr %6, i64 0, i64 %25, !dbg !55
  %27 = load i32, ptr %26, align 4, !dbg !55
  %28 = icmp sgt i32 %24, %27, !dbg !56
  br i1 %28, label %29, label %41, !dbg !57

29:                                               ; preds = %21
  call void @llvm.dbg.declare(metadata ptr %10, metadata !58, metadata !DIExpression()), !dbg !60
  %30 = load i64, ptr %8, align 8, !dbg !61
  %31 = getelementptr inbounds [4 x i32], ptr %6, i64 0, i64 %30, !dbg !62
  %32 = load i32, ptr %31, align 4, !dbg !62
  store i32 %32, ptr %10, align 4, !dbg !60
  %33 = load i64, ptr %9, align 8, !dbg !63
  %34 = getelementptr inbounds [4 x i32], ptr %6, i64 0, i64 %33, !dbg !64
  %35 = load i32, ptr %34, align 4, !dbg !64
  %36 = load i64, ptr %8, align 8, !dbg !65
  %37 = getelementptr inbounds [4 x i32], ptr %6, i64 0, i64 %36, !dbg !66
  store i32 %35, ptr %37, align 4, !dbg !67
  %38 = load i32, ptr %10, align 4, !dbg !68
  %39 = load i64, ptr %9, align 8, !dbg !69
  %40 = getelementptr inbounds [4 x i32], ptr %6, i64 0, i64 %39, !dbg !70
  store i32 %38, ptr %40, align 4, !dbg !71
  br label %41, !dbg !72

41:                                               ; preds = %29, %21
  br label %42, !dbg !73

42:                                               ; preds = %41
  %43 = load i64, ptr %9, align 8, !dbg !74
  %44 = add nsw i64 %43, 1, !dbg !74
  store i64 %44, ptr %9, align 8, !dbg !74
  br label %17, !dbg !75, !llvm.loop !76

45:                                               ; preds = %17
  br label %46, !dbg !79

46:                                               ; preds = %45
  %47 = load i64, ptr %8, align 8, !dbg !80
  %48 = add nsw i64 %47, 1, !dbg !80
  store i64 %48, ptr %8, align 8, !dbg !80
  br label %11, !dbg !81, !llvm.loop !82

49:                                               ; preds = %11
  %50 = getelementptr inbounds [4 x i32], ptr %6, i64 0, i64 2, !dbg !84
  %51 = load i32, ptr %50, align 8, !dbg !84
  ret i32 %51, !dbg !85
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg) #2

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nocallback nofree nounwind willreturn memory(argmem: readwrite) }

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!2, !3, !4, !5, !6, !7, !8}
!llvm.ident = !{!9}

!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, splitDebugInlining: false, nameTableKind: None)
!1 = !DIFile(filename: "main_bubble_sort/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "a24e29cdb97987e71e641f8184a0f71b")
!2 = !{i32 7, !"Dwarf Version", i32 5}
!3 = !{i32 2, !"Debug Info Version", i32 3}
!4 = !{i32 1, !"wchar_size", i32 4}
!5 = !{i32 8, !"PIC Level", i32 2}
!6 = !{i32 7, !"PIE Level", i32 2}
!7 = !{i32 7, !"uwtable", i32 2}
!8 = !{i32 7, !"frame-pointer", i32 2}
!9 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!10 = distinct !DISubprogram(name: "main", scope: !1, file: !1, line: 1, type: !11, scopeLine: 2, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !17)
!11 = !DISubroutineType(types: !12)
!12 = !{!13, !13, !14}
!13 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!14 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !15, size: 64)
!15 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !16, size: 64)
!16 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!17 = !{}
!18 = !DILocalVariable(name: "argc", arg: 1, scope: !10, file: !1, line: 1, type: !13)
!19 = !DILocation(line: 1, column: 15, scope: !10)
!20 = !DILocalVariable(name: "argv", arg: 2, scope: !10, file: !1, line: 1, type: !14)
!21 = !DILocation(line: 1, column: 27, scope: !10)
!22 = !DILocalVariable(name: "a", scope: !10, file: !1, line: 3, type: !23)
!23 = !DICompositeType(tag: DW_TAG_array_type, baseType: !13, size: 128, elements: !24)
!24 = !{!25}
!25 = !DISubrange(count: 4)
!26 = !DILocation(line: 3, column: 6, scope: !10)
!27 = !DILocalVariable(name: "length", scope: !10, file: !1, line: 4, type: !28)
!28 = !DIBasicType(name: "long", size: 64, encoding: DW_ATE_signed)
!29 = !DILocation(line: 4, column: 7, scope: !10)
!30 = !DILocalVariable(name: "i", scope: !31, file: !1, line: 5, type: !28)
!31 = distinct !DILexicalBlock(scope: !10, file: !1, line: 5, column: 2)
!32 = !DILocation(line: 5, column: 12, scope: !31)
!33 = !DILocation(line: 5, column: 7, scope: !31)
!34 = !DILocation(line: 5, column: 19, scope: !35)
!35 = distinct !DILexicalBlock(scope: !31, file: !1, line: 5, column: 2)
!36 = !DILocation(line: 5, column: 23, scope: !35)
!37 = !DILocation(line: 5, column: 21, scope: !35)
!38 = !DILocation(line: 5, column: 2, scope: !31)
!39 = !DILocalVariable(name: "j", scope: !40, file: !1, line: 6, type: !28)
!40 = distinct !DILexicalBlock(scope: !41, file: !1, line: 6, column: 3)
!41 = distinct !DILexicalBlock(scope: !35, file: !1, line: 5, column: 36)
!42 = !DILocation(line: 6, column: 13, scope: !40)
!43 = !DILocation(line: 6, column: 17, scope: !40)
!44 = !DILocation(line: 6, column: 8, scope: !40)
!45 = !DILocation(line: 6, column: 20, scope: !46)
!46 = distinct !DILexicalBlock(scope: !40, file: !1, line: 6, column: 3)
!47 = !DILocation(line: 6, column: 24, scope: !46)
!48 = !DILocation(line: 6, column: 22, scope: !46)
!49 = !DILocation(line: 6, column: 3, scope: !40)
!50 = !DILocation(line: 7, column: 10, scope: !51)
!51 = distinct !DILexicalBlock(scope: !52, file: !1, line: 7, column: 8)
!52 = distinct !DILexicalBlock(scope: !46, file: !1, line: 6, column: 37)
!53 = !DILocation(line: 7, column: 8, scope: !51)
!54 = !DILocation(line: 7, column: 17, scope: !51)
!55 = !DILocation(line: 7, column: 15, scope: !51)
!56 = !DILocation(line: 7, column: 13, scope: !51)
!57 = !DILocation(line: 7, column: 8, scope: !52)
!58 = !DILocalVariable(name: "tmp", scope: !59, file: !1, line: 8, type: !13)
!59 = distinct !DILexicalBlock(scope: !51, file: !1, line: 7, column: 21)
!60 = !DILocation(line: 8, column: 9, scope: !59)
!61 = !DILocation(line: 8, column: 17, scope: !59)
!62 = !DILocation(line: 8, column: 15, scope: !59)
!63 = !DILocation(line: 9, column: 14, scope: !59)
!64 = !DILocation(line: 9, column: 12, scope: !59)
!65 = !DILocation(line: 9, column: 7, scope: !59)
!66 = !DILocation(line: 9, column: 5, scope: !59)
!67 = !DILocation(line: 9, column: 10, scope: !59)
!68 = !DILocation(line: 10, column: 12, scope: !59)
!69 = !DILocation(line: 10, column: 7, scope: !59)
!70 = !DILocation(line: 10, column: 5, scope: !59)
!71 = !DILocation(line: 10, column: 10, scope: !59)
!72 = !DILocation(line: 11, column: 4, scope: !59)
!73 = !DILocation(line: 12, column: 3, scope: !52)
!74 = !DILocation(line: 6, column: 33, scope: !46)
!75 = !DILocation(line: 6, column: 3, scope: !46)
!76 = distinct !{!76, !49, !77, !78}
!77 = !DILocation(line: 12, column: 3, scope: !40)
!78 = !{!"llvm.loop.mustprogress"}
!79 = !DILocation(line: 13, column: 2, scope: !41)
!80 = !DILocation(line: 5, column: 32, scope: !35)
!81 = !DILocation(line: 5, column: 2, scope: !35)
!82 = distinct !{!82, !38, !83, !78}
!83 = !DILocation(line: 13, column: 2, scope: !31)
!84 = !DILocation(line: 15, column: 9, scope: !10)
!85 = !DILocation(line: 15, column: 2, scope: !10)
